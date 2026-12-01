//! Host-memory admission for speculative texture work and reusable upload storage.
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

const MIB: u64 = 1 << 20;
const GIB: u64 = 1 << 30;
static PRESSURED: AtomicBool = AtomicBool::new(false);
static HEADROOM: AtomicU64 = AtomicU64::new(u64::MAX);

fn memory_status() -> Option<MEMORYSTATUSEX> {
    // SAFETY: the API initializes the fields of a correctly sized structure.
    let mut status: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    status.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
    (unsafe { GlobalMemoryStatusEx(&mut status) } != 0).then_some(status)
}

// The texture sweep may run for seconds inside a single submitted frame.
static NEXT_COMMIT_SAMPLE: AtomicU64 = AtomicU64::new(0);
static AVAILABLE_COMMIT: AtomicU64 = AtomicU64::new(u64::MAX);
static RETRY_UPLOAD_AT: AtomicU64 = AtomicU64::new(0);

pub(crate) fn allocation_error(error: &windows::core::Error) {
    if error.code() == windows::Win32::Foundation::E_OUTOFMEMORY {
        RETRY_UPLOAD_AT.fetch_max(crate::host::coarse_ms().saturating_add(500), Ordering::Relaxed);
    }
}

thread_local! {
    static STAGING_DEFERRED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub(crate) fn note_staging_deferred() {
    STAGING_DEFERRED.set(true);
}

pub(crate) fn take_staging_deferred() -> bool {
    STAGING_DEFERRED.replace(false)
}

pub(crate) fn upload_refused() -> bool {
    crate::host::coarse_ms() < RETRY_UPLOAD_AT.load(Ordering::Relaxed)
}

fn sample_commit(now: u64) -> u64 {
    let next = NEXT_COMMIT_SAMPLE.load(Ordering::Relaxed);
    if now >= next
        && NEXT_COMMIT_SAMPLE
            .compare_exchange(next, now.saturating_add(32), Ordering::Relaxed, Ordering::Relaxed)
            .is_ok()
        && let Some(status) = memory_status()
    {
        AVAILABLE_COMMIT.store(status.ullAvailPageFile, Ordering::Relaxed);
    }
    AVAILABLE_COMMIT.load(Ordering::Relaxed)
}

fn has_upload_reserve(commit: u64, bake: bool) -> bool {
    // Keep a protective floor against Rust/game OOM aborts without starving
    // bindless world textures or one-shot ped decoration bakes when steady-state
    // commit headroom sits in the 1-4 GiB range on 32 GiB hosts.
    commit >= if bake { 256 * MIB } else { 512 * MIB }
}

fn has_growth_reserve(commit: u64, bake: bool) -> bool {
    // Growing a fresh 64 MiB upload block for speculative bindless prefetch
    // requires more headroom than reusing slices already committed inside the
    // staging pool.
    commit >= if bake { 256 * MIB } else { 1024 * MIB }
}

/// Leave commit for game allocations and submissions already in flight while
/// still letting bindless textures and one-shot material bakes upload.
pub(crate) fn admit_texture_pass(bake: bool) -> bool {
    let now = crate::host::coarse_ms();
    if now < RETRY_UPLOAD_AT.load(Ordering::Relaxed) {
        return false;
    }
    has_upload_reserve(sample_commit(now), bake)
}

/// Whether the staging allocator may commit a brand-new OS upload buffer
/// (reusing existing free ranges in already-committed pool blocks stays open
/// whenever `admit_texture_pass` is true).
pub(crate) fn allow_staging_growth(bake: bool) -> bool {
    let now = crate::host::coarse_ms();
    if now < RETRY_UPLOAD_AT.load(Ordering::Relaxed) {
        return false;
    }
    has_growth_reserve(sample_commit(now), bake)
}

/// The budgets of a smaller PC: with 32 GiB of RAM or less, or forced with
/// `VICTORY_RESIDENCY_LIMITED=1` (`=0` forces them off). On a 48 GiB PC with
/// a 12 GB RDNA2 card the driver still lost the device as the world streamed
/// in until these were forced on (Belobug fix loop, iterations 17-18).
pub(crate) fn limited_host_ram() -> bool {
    static LIMITED: OnceLock<bool> = OnceLock::new();
    *LIMITED.get_or_init(|| {
        let forced = std::env::var("VICTORY_RESIDENCY_LIMITED").ok();
        let limited = match forced.as_deref() {
            Some("1") => true,
            Some("0") => false,
            _ => memory_status().is_some_and(|s| s.ullTotalPhys <= 32 * GIB),
        };
        if forced.is_some() {
            tracing::info!(limited, "host-memory budgets of a smaller PC (VICTORY_RESIDENCY_LIMITED)");
        }
        limited
    })
}

fn next_pressure(was: bool, physical: u64, commit: u64) -> bool {
    if was {
        physical < 5 * GIB || commit < 6 * GIB
    } else {
        physical <= 3 * GIB || commit <= 4 * GIB
    }
}

/// When [`refresh`] last looked (`crate::host::coarse_ms`; 0: not yet).
static LOOKED: AtomicU64 = AtomicU64::new(0);

/// The look at the PC's memory while nothing is submitted (from KyleS98/VIctory-Neo). [`refresh`]
/// is made by the submissions' sweep, and where the world loads the title can go a long while
/// without a submission: in a run on 2026-11-30 there the PC's free memory fell from 9 GB to
/// 364 MB in forty seconds with nothing handed back, because nothing looked. So a thread of its
/// own makes the hand-back's look ([`trim::look`]) once a second whenever the sweep has not for
/// two. It only looks: what is handed back, and when, is decided there.
#[cfg(not(test))]
fn watch_while_idle() {
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(|| {
        let spawned = std::thread::Builder::new().name("victory-memory-watch".into()).spawn(|| {
            loop {
                std::thread::sleep(std::time::Duration::from_secs(1));
                let now = crate::host::coarse_ms();
                if now.saturating_sub(LOOKED.load(Ordering::Relaxed)) < 2_000 {
                    continue;
                }
                if let Some(status) = memory_status() {
                    trim::look(status.ullAvailPhys, status.ullTotalPhys);
                }
            }
        });
        if let Err(error) = spawned {
            tracing::warn!(target: "victory_gpu::memory", %error, "no thread to look at the PC's memory while nothing is submitted");
        }
    });
}

/// Called by the once-per-second submission sweep. A failed sample keeps the last good state.
pub(crate) fn refresh() {
    LOOKED.store(crate::host::coarse_ms().max(1), Ordering::Relaxed);
    #[cfg(not(test))]
    watch_while_idle();
    let Some(status) = memory_status() else { return };
    let (physical, commit) = (status.ullAvailPhys, status.ullAvailPageFile);
    HEADROOM.store(physical.min(commit), Ordering::Relaxed);
    trim::look(physical, status.ullTotalPhys);
    let was = pressured();
    let pressure = next_pressure(was, physical, commit);
    if pressure != was {
        PRESSURED.store(pressure, Ordering::Relaxed);
        if pressure {
            tracing::warn!(
                pid = std::process::id(),
                frame = crate::frame::current(),
                physical_free_mib = physical >> 20,
                available_commit_mib = commit >> 20,
                buffer_mirror_span_mib = crate::shadow::live_span_bytes() >> 20,
                texture_staging_mib = crate::texture::live_staging_bytes() >> 20,
                spare_scratch_mib = crate::host::ALIVE[4].load(Ordering::Relaxed) >> 20,
                game_filled_gpu_texture_mib = crate::resource::KINDS[1].load(Ordering::Relaxed) >> 20,
                "host memory pressure: limiting texture prefetch and idle upload storage"
            );
        } else {
            tracing::info!(physical_free_mib = physical >> 20, available_commit_mib = commit >> 20, "host memory pressure cleared");
        }
    }
}

pub(crate) fn headroom() -> Option<u64> {
    let bytes = HEADROOM.load(Ordering::Relaxed);
    (bytes != u64::MAX).then_some(bytes)
}

pub(crate) fn pressured() -> bool {
    PRESSURED.load(Ordering::Relaxed)
}

/// True when OS commit headroom is critically low (< 1.5 GiB) or an allocation
/// just failed with `E_OUTOFMEMORY`, requiring emergency throttling.
pub(crate) fn critical_commit() -> bool {
    let now = crate::host::coarse_ms();
    now < RETRY_UPLOAD_AT.load(Ordering::Relaxed) || sample_commit(now) < 1536 * MIB
}

/// A soft per-frame admission limit. A single texture can cross it. The
/// queue retains unserved slots so they can be retried on later frames.
pub(crate) fn prefetch_limit(bytes: u64, pressure: bool, critical: bool, limited: bool, staging: u64) -> u64 {
    if critical {
        bytes.min(16 << 20)
    } else if pressure || (limited && staging >= GIB) {
        bytes.min(64 << 20)
    } else {
        bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bake_and_lookahead_leave_room_for_live_game_allocations() {
        for (commit, bake, lookahead, growth) in [
            (128 * MIB, false, false, false),
            (256 * MIB, true, false, false),
            (512 * MIB, true, true, false),
            (768 * MIB, true, true, false),
            (1024 * MIB, true, true, true),
        ] {
            assert_eq!(has_upload_reserve(commit, true), bake);
            assert_eq!(has_upload_reserve(commit, false), lookahead);
            assert_eq!(has_growth_reserve(commit, false), growth);
        }
    }

    #[test]
    fn either_constraint_enters_pressure_and_both_must_recover() {
        assert!(next_pressure(false, 12 * GIB, 4 * GIB));
        assert!(next_pressure(false, 3 * GIB, 16 * GIB));
        assert!(next_pressure(true, 4 * GIB, 7 * GIB));
        assert!(next_pressure(true, 6 * GIB, 5 * GIB));
        assert!(!next_pressure(true, 5 * GIB, 6 * GIB));
        assert!(!next_pressure(false, 4 * GIB, 5 * GIB));
    }

    #[test]
    fn prefetch_respects_existing_budgets_and_resumes_after_recovery() {
        assert_eq!(prefetch_limit(512 << 20, false, false, true, GIB), 64 << 20);
        assert_eq!(prefetch_limit(512 << 20, false, false, true, GIB - 1), 512 << 20);
        assert_eq!(prefetch_limit(512 << 20, false, false, false, 2 * GIB), 512 << 20);
        assert_eq!(prefetch_limit(0, true, true, false, 0), 0);
        assert_eq!(prefetch_limit(8 << 20, true, true, false, 0), 8 << 20);
        assert_eq!(prefetch_limit(512 << 20, true, false, false, 0), 64 << 20);
        assert_eq!(prefetch_limit(512 << 20, true, true, false, 0), 16 << 20);
        assert_eq!(prefetch_limit(192 << 20, false, false, false, 0), 192 << 20);
    }
}

/// The PC's memory free now, in bytes (0 if Windows does not say).
pub(crate) fn physical_free() -> u64 {
    memory_status().map_or(0, |s| s.ullAvailPhys)
}

/// The process's private bytes and the PC memory the card has in use for it (DXGI's non-local
/// group), for the hand-back's line.
pub(crate) fn where_memory_is() -> (u64, u64) {
    use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    let mut c = PROCESS_MEMORY_COUNTERS { cb: size_of::<PROCESS_MEMORY_COUNTERS>() as u32, ..Default::default() };
    // SAFETY: our own process and a sized structure.
    unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, c.cb) };
    let shared = crate::host::host().and_then(|h| h.video_memory()).map_or(0, |[_, _, _, used]| used);
    (c.PagefileUsage as u64, shared)
}

/// Hand-backs since the start, and the MB they gave back (for the log's PC line).
pub(crate) static HANDED_BACK: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

/// The process's cold memory is handed back to Windows when the PC runs short of memory, and
/// for the process's size. Ported from KyleS98/VIctory-Neo (`residency.rs`, 2026-12-01), whose
/// measurements these are.
///
/// **On unless turned off**: `VICTORY_LOW_MEMORY=0` (the launcher's *Memory hand-back: Off*)
/// turns it off; `VICTORY_TRIM=0` turns everything off; `VICTORY_TRIM_MB` and
/// `VICTORY_TRIM_SET_MB` give the lines outright.
///
/// When the PC runs short: below `VICTORY_TRIM_MB` MB free, or unless that is given below a
/// tenth of the PC's memory, 3 GiB at least and 8 GiB at most. For its size: whenever the
/// process holds more than two fifths of the PC's memory (6 GiB at least, 20 at most) in its
/// working set, no sooner than two minutes after the last time.
///
/// Most of what the process holds in memory it does not touch: on a 64 GB PC a working set of
/// 40.0 GB, emptied once, was 2.3 GB, and 3.8 GB half a minute later with the game running on
/// (the display driver's shader cache files, the title's heaps as it left them, windows of title
/// memory nothing reads again). Windows takes such pages itself when memory runs out, but late,
/// and from every program at once: a session that ran down to 2.6 GB free stood still for
/// 16.8 s. What is taken stays valid (a page touched again comes back without the disk while it
/// is still in memory) and nothing the title or the layer reads changes. Measured in a mission
/// of 34 minutes on a 32 GB PC (VIctory-Neo issue 39): 19.1 real fps where earlier sessions had
/// 17.3 to 17.7, 36 frames over 100 ms a minute against 42 to 52, the working set's median 11.7
/// GB against 18 to 20; the ten seconds around each hand-back had more long frames (52 a minute
/// against 35 elsewhere).
///
/// **Not while the display driver makes pipelines** ([`quiet`]): taken out while the driver
/// read its cache files, a run stood still in the driver's lock and the title ended itself. So
/// for its size only after a minute without a pipeline made or loaded; when the PC is short of
/// memory, after ten seconds of that, or at once below a third of the line.
mod trim {
    use super::{GIB, MIB};
    use std::sync::OnceLock;
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

    static BUSY: AtomicBool = AtomicBool::new(false);
    /// When the last one ended (coarse ms; 0: none yet), and what it gave back, bytes.
    static LAST: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

    /// The line in bytes under which memory is short on a PC of `total` bytes; `None`: off.
    pub(super) fn line(total: u64, off: bool, mb: Option<u64>) -> Option<u64> {
        if off {
            return None;
        }
        Some(mb.map_or((total / 10).clamp(3 * GIB, 8 * GIB), |mb| mb * MIB))
    }

    /// The size in bytes over which the process's memory is handed back whatever the PC has
    /// free: a number of MB, or `auto` (two fifths of the PC's memory, 6 GiB at least and 20
    /// at most). `None`: not for its size.
    pub(super) fn set_line(total: u64, off: bool, spec: Option<&str>) -> Option<u64> {
        match spec.map(str::trim) {
            _ if off => None,
            None | Some("") | Some("0") => None,
            Some("auto") => Some((total / 5 * 2).clamp(6 * GIB, 20 * GIB)),
            Some(v) => v.parse::<u64>().ok().filter(|mb| *mb > 0).map(|mb| mb * MIB),
        }
    }

    /// The two lines of a PC of `total` bytes: free memory under which, and the process's
    /// size over which.
    pub(super) fn lines(total: u64, on: bool, off: bool, mb: Option<u64>, set: Option<&str>) -> (Option<u64>, Option<u64>) {
        let short = if on || mb.is_some() { line(total, off, mb) } else { None };
        let size = match set {
            Some(spec) => set_line(total, off, Some(spec)),
            None if on => set_line(total, off, Some("auto")),
            None => None,
        };
        (short, size)
    }

    /// The two lines here, as the switches give them (read once, and said once).
    fn asked(total: u64) -> (Option<u64>, Option<u64>) {
        static ASKED: OnceLock<(bool, Option<u64>, Option<String>, bool)> = OnceLock::new();
        static SAID: AtomicBool = AtomicBool::new(false);
        let (off, mb, set, on) = ASKED.get_or_init(|| {
            (
                std::env::var_os("VICTORY_TRIM").is_some_and(|v| v == "0"),
                std::env::var("VICTORY_TRIM_MB").ok().and_then(|v| v.trim().parse::<u64>().ok()),
                std::env::var("VICTORY_TRIM_SET_MB").ok(),
                std::env::var("VICTORY_LOW_MEMORY").ok().as_deref().map(str::trim) != Some("0"),
            )
        });
        let lines = lines(total, *on, *off, *mb, set.as_deref());
        if total != 0 && !SAID.swap(true, Ordering::Relaxed) {
            tracing::info!(
                target: "victory_gpu::memory",
                "handing the process's untouched memory back to Windows is {} (VICTORY_LOW_MEMORY=0: off; the PC has {} MB installed): it is handed back {}",
                if *on { "on" } else { "off" },
                total / MIB,
                match lines {
                    (None, None) => "never".to_owned(),
                    (short, size) => format!(
                        "{}{}",
                        short.map_or(String::new(), |l| format!("below {} MB free", l / MIB)),
                        size.map_or(String::new(), |l| format!("{}above {} MB held", if short.is_some() { ", and " } else { "" }, l / MIB)),
                    ),
                }
            );
        }
        lines
    }

    /// How long after a trim that gave back `gave` bytes the next may come, ms.
    pub(super) fn rest(gave: u64) -> u64 {
        if gave < 512 * MIB { 120_000 } else { 30_000 }
    }

    fn working_set() -> u64 {
        use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
        use windows_sys::Win32::System::Threading::GetCurrentProcess;
        let mut c = PROCESS_MEMORY_COUNTERS { cb: size_of::<PROCESS_MEMORY_COUNTERS>() as u32, ..Default::default() };
        // SAFETY: our own process and a sized structure.
        unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, c.cb) };
        c.WorkingSetSize as u64
    }

    /// Asked once a second with the PC's free and whole memory.
    pub(super) fn look(physical: u64, total: u64) {
        let (line, set) = asked(total);
        if line.is_none() && set.is_none() {
            return;
        }
        let quiet = super::quiet();
        let short = line.filter(|line| physical < *line && (quiet >= 10_000 || physical < *line / 3));
        // (The process's size is asked for only where the PC is not short already.)
        let large = if short.is_none() && quiet >= 60_000 { set.filter(|set| working_set() >= *set) } else { None };
        if short.is_none() && large.is_none() {
            return;
        }
        let now = crate::host::coarse_ms();
        let last = LAST[0].load(Ordering::Relaxed);
        let wait = rest(LAST[1].load(Ordering::Relaxed)).max(if short.is_some() { 0 } else { 120_000 });
        if last != 0 && now.saturating_sub(last) < wait {
            return;
        }
        if BUSY.swap(true, Ordering::Relaxed) {
            return;
        }
        let spawned = std::thread::Builder::new().name("victory-trim".into()).spawn(move || {
            use windows_sys::Win32::System::ProcessStatus::K32EmptyWorkingSet;
            use windows_sys::Win32::System::Threading::GetCurrentProcess;
            let (set, began) = (working_set(), std::time::Instant::now());
            // SAFETY: our own process; the call takes pages out of its working set and changes
            // nothing they hold.
            let ok = unsafe { K32EmptyWorkingSet(GetCurrentProcess()) } != 0;
            let took = began.elapsed().as_millis();
            let free = super::physical_free();
            let (private, shared) = super::where_memory_is();
            let gave = free.saturating_sub(physical);
            let why = match (short, large) {
                (Some(line), _) => format!("the PC ran short of memory ({} MB free, under the line of {} MB)", physical / MIB, line / MIB),
                (None, Some(line)) => format!("the process held {} MB, over the line of {} MB", set / MIB, line / MIB),
                (None, None) => String::new(),
            };
            tracing::warn!(
                target: "victory_gpu::memory",
                "{why}: the process's memory it does not touch was handed back in {took} ms (VICTORY_LOW_MEMORY=0: not done): \
                 {} -> {} MB in the working set, {} MB free now{}; {} MB private, {} MB of the PC's memory shared with the card in use",
                set / MIB,
                working_set() / MIB,
                free / MIB,
                if ok { "" } else { "; Windows refused" },
                private / MIB,
                shared / MIB
            );
            super::HANDED_BACK[0].fetch_add(1, Ordering::Relaxed);
            super::HANDED_BACK[1].fetch_add(gave / MIB, Ordering::Relaxed);
            LAST[1].store(gave, Ordering::Relaxed);
            LAST[0].store(crate::host::coarse_ms().max(1), Ordering::Relaxed);
            BUSY.store(false, Ordering::Relaxed);
        });
        if spawned.is_err() {
            BUSY.store(false, Ordering::Relaxed);
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn lines_of_a_16_gb_pc() {
            let total = 16 * GIB;
            assert_eq!(line(total, false, None), Some(3 * GIB));
            assert_eq!(set_line(total, false, Some("auto")), Some(total / 5 * 2));
            assert_eq!(lines(total, false, false, None, None), (None, None));
            assert_eq!(lines(total, true, true, None, None), (None, None));
            assert_eq!(lines(64 * GIB, true, false, None, None), (Some(64 * GIB / 10), Some(20 * GIB)));
            assert_eq!(rest(100 * MIB), 120_000);
        }
    }
}

/// How long the display driver has been left alone, ms: since a host pipeline was last made or
/// loaded, 0 while one waits to be made. Asked once a second, which is how fine it is.
fn quiet() -> u64 {
    static SEEN: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];
    let now = crate::host::coarse_ms().max(1);
    let made = crate::pipeline::made_so_far();
    if crate::pipeline::making() > 0 || SEEN[0].swap(made, Ordering::Relaxed) != made || SEEN[1].load(Ordering::Relaxed) == 0 {
        SEEN[1].store(now, Ordering::Relaxed);
        return 0;
    }
    now.saturating_sub(SEEN[1].load(Ordering::Relaxed))
}
