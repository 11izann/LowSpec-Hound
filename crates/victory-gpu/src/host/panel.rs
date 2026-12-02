//! Diagnostics: the run's numbers on the picture (`VICTORY_PANEL=1`; off by
//! default; F3 shows and hides it while our window has the focus): white
//! text on a black box in the upper left corner of what is shown, so that a
//! screenshot carries them, with what it costs itself on the submitting
//! thread. Made again twice a second from the counters of
//! the frame-rate line, memory and textures; a frame itself only copies the
//! box out of a buffer in the card's memory. Copied onto the swap chain's
//! buffer, behind the title's picture: saved frames and the frame recorder
//! see the title's own.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_F3};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

use super::{Host, HostList, transition};

/// How often the numbers change.
const EVERY: Duration = Duration::from_millis(500);

/// A character's dots, and with the space beside and below it.
const GLYPH: (u32, u32) = (5, 7);
const CELL: (u32, u32) = (6, 9);
/// The graphs' samples (LowSpec-Hound): the frame rate (0 to 30), the game's CPU, its memory
/// against the PC's, the card's memory against its budget; one a dot across the large graph,
/// the newest on the right (two minutes at [`EVERY`]).
const GRAPHS: usize = 4;
const HISTORY: usize = (W - 8) as usize;
/// Frame times kept for the 1 % low.
const TIMES: usize = 600;

/// The texts are put into one of these in turn: the card reads the others,
/// at most half a second old.
const UPLOADS: usize = 4;

fn asked() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| crate::switch::on("VICTORY_PANEL"))
}

/// Whether it is shown now.
fn shown() -> &'static AtomicBool {
    static SHOWN: OnceLock<AtomicBool> = OnceLock::new();
    SHOWN.get_or_init(|| AtomicBool::new(asked()))
}

/// F3 was pressed since the last call, with one of our windows in front.
fn pressed() -> bool {
    static DOWN: AtomicBool = AtomicBool::new(false);
    // SAFETY: a plain query.
    let down = unsafe { GetAsyncKeyState(i32::from(VK_F3)) } < 0;
    if DOWN.swap(down, Ordering::Relaxed) || !down {
        return false;
    }
    let mut process = 0;
    // SAFETY: plain queries; room for the answer.
    unsafe { GetWindowThreadProcessId(GetForegroundWindow(), &mut process) };
    process == std::process::id()
}

/// Seven rows of five dots, the leftmost the highest bit.
#[rustfmt::skip]
const fn glyph(c: u8) -> [u8; 7] {
    match c {
        b'0' => [0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110],
        b'1' => [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        b'2' => [0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111],
        b'3' => [0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110],
        b'4' => [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
        b'5' => [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
        b'6' => [0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110],
        b'7' => [0b11111, 0b00001, 0b00010, 0b00010, 0b00100, 0b00100, 0b00100],
        b'8' => [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110],
        b'9' => [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100],
        b'A' => [0b00100, 0b01010, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001],
        b'B' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110],
        b'C' => [0b01111, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b01111],
        b'D' => [0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110],
        b'E' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111],
        b'F' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000],
        b'G' => [0b01111, 0b10000, 0b10000, 0b10011, 0b10001, 0b10001, 0b01111],
        b'H' => [0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        b'I' => [0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        b'J' => [0b00111, 0b00010, 0b00010, 0b00010, 0b00010, 0b10010, 0b01100],
        b'K' => [0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001],
        b'L' => [0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111],
        b'M' => [0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001],
        b'N' => [0b10001, 0b11001, 0b11001, 0b10101, 0b10011, 0b10011, 0b10001],
        b'O' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        b'P' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000],
        b'Q' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101],
        b'R' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001],
        b'S' => [0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110],
        b'T' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
        b'U' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        b'V' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100],
        b'W' => [0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b11011, 0b10001],
        b'X' => [0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001],
        b'Y' => [0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100],
        b'Z' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111],
        b'.' => [0, 0, 0, 0, 0, 0b01100, 0b01100],
        b'/' => [0b00001, 0b00010, 0b00010, 0b00100, 0b01000, 0b01000, 0b10000],
        b'-' => [0, 0, 0, 0b11111, 0, 0, 0],
        b'%' => [0b11001, 0b11010, 0b00010, 0b00100, 0b01000, 0b01011, 0b10011],
        b':' => [0, 0b01100, 0b01100, 0, 0b01100, 0b01100, 0],
        b' ' => [0; 7],
        _ => [0b11111, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11111],
    }
}

// ── LowSpec-Hound's look (2026-12-02) ─────────────────────────────────────
// A dark box with a lilac rim, the logo in pixels at the top left, the frame
// rate in large type, a graph of it, then tagged blocks (GPU, CPU, RAM, DRAW)
// whose numbers turn amber near a limit and red past it, three small graphs
// and a footer. Painted in dots of a palette ([`PALETTE`]), each dot `scale`
// pixels each way; still made twice a second on the CPU and copied as before.

/// The box in dots.
const W: u32 = 250;
const H: u32 = 196;

/// The palette, sRGB. Indices are what a [`Canvas`] holds.
const BG: u8 = 0;
const RIM_C: u8 = 1;
const TEXT_C: u8 = 2;
const DIM: u8 = 3;
const ACCENT: u8 = 4;
const WARN: u8 = 5;
const BAD: u8 = 6;
const FILL: u8 = 7;
const GRID: u8 = 8;
const TAG: u8 = 9;
const LOGO: [u8; 4] = [10, 11, 12, 13];
const PALETTE: [[u8; 3]; 14] = [
    [0x12, 0x0a, 0x1c], // background
    [0xb4, 0x55, 0xff], // rim
    [0xec, 0xe6, 0xf5], // text
    [0x8c, 0x7f, 0xa3], // dim text
    [0xc8, 0x6b, 0xff], // accent
    [0xff, 0xc9, 0x4d], // near a limit
    [0xff, 0x54, 0x68], // past it
    [0x5e, 0x24, 0x9c], // graph fill
    [0x2a, 0x1c, 0x3a], // grid
    [0x24, 0x16, 0x3a], // a block's tag
    [0x5b, 0x1a, 0x8c], // logo, darkest
    [0x8e, 0x35, 0xd6],
    [0xb4, 0x55, 0xff],
    [0xe9, 0xb8, 0xff], // logo, the eyes' light
];

/// The logo's left half, 15 dots of 26 rows (mirrored for the right): `.` none, `1` to `4`
/// [`LOGO`]'s shades. Redrawn in dots from LowSpec-Hound's logo.
const LOGO_HALF: [&str; 26] = [
    "......121......",
    ".....1221......",
    "....122........",
    "....223........",
    "...2233........",
    "..22233........",
    ".122331........",
    ".222331..11....",
    ".223331..134...",
    "2223331..1221..",
    "2223331........",
    "2223331........",
    "2223331........",
    ".223331........",
    "..23331........",
    "..22331........",
    "...2331........",
    "....231........",
    "...............",
    ".......1.......",
    ".......22......",
    ".......2231....",
    ".......22333222",
    ".......22223333",
    ".........222233",
    "...........2222",
];

/// The box's size in pixels, a dot being `scale` of them each way.
const fn size(scale: u32) -> (u32, u32) {
    (W * scale, H * scale)
}

/// Pixels to a dot for a picture that high.
fn scale(height: u32) -> u32 {
    (height / 540).max(1)
}

/// Dots of palette indices.
struct Canvas {
    dots: Vec<u8>,
}

impl Canvas {
    fn new() -> Canvas {
        Canvas { dots: vec![BG; (W * H) as usize] }
    }

    fn dot(&mut self, x: u32, y: u32, c: u8) {
        if x < W && y < H {
            self.dots[(y * W + x) as usize] = c;
        }
    }

    fn rect(&mut self, x: u32, y: u32, w: u32, h: u32, c: u8) {
        for yy in y..(y + h).min(H) {
            for xx in x..(x + w).min(W) {
                self.dots[(yy * W + xx) as usize] = c;
            }
        }
    }

    /// `s` from `x`, `y` (its top), each glyph dot `big` dots; the x after it.
    fn text(&mut self, x: u32, y: u32, s: &str, c: u8, big: u32) -> u32 {
        let mut at = x;
        for ch in s.bytes() {
            let rows = glyph(ch.to_ascii_uppercase());
            for (r, row) in rows.iter().enumerate() {
                for col in 0..GLYPH.0 {
                    if (row >> (GLYPH.0 - 1 - col)) & 1 != 0 {
                        self.rect(at + col * big, y + r as u32 * big, big, big, c);
                    }
                }
            }
            at += CELL.0 * big;
        }
        at
    }

    /// Spans of text in their colours, one after the other.
    fn spans(&mut self, x: u32, y: u32, spans: &[(String, u8)], big: u32) -> u32 {
        spans.iter().fold(x, |at, (s, c)| self.text(at, y, s, *c, big))
    }

    fn logo(&mut self, x: u32, y: u32) {
        for (r, half) in LOGO_HALF.iter().enumerate() {
            let left: Vec<u8> = half.bytes().collect();
            let row: Vec<u8> = left.iter().copied().chain(left.iter().rev().copied()).collect();
            for (k, d) in row.iter().enumerate() {
                if (b'1'..=b'4').contains(d) {
                    self.dot(x + k as u32, y + r as u32, LOGO[usize::from(d - b'1')]);
                }
            }
        }
    }

    /// A graph of `samples` (0 to 1, the newest on the right) in `w` by `h` dots: a grid line at
    /// each quarter, the area under it filled and its top drawn.
    fn graph(&mut self, x: u32, y: u32, w: u32, h: u32, samples: &[f32], label: &str) {
        self.rect(x, y, w, h, BG);
        for q in 1..4 {
            let gy = y + h * q / 4;
            for gx in (x..x + w).step_by(2) {
                self.dot(gx, gy, GRID);
            }
        }
        for col in 0..w {
            let back = (w - 1 - col) as usize;
            let Some(&v) = samples.len().checked_sub(1 + back).and_then(|k| samples.get(k)) else {
                continue;
            };
            let top = ((1.0 - v.clamp(0.0, 1.0)) * (h - 1) as f32).round() as u32;
            for yy in top + 1..h {
                self.dot(x + col, y + yy, FILL);
            }
            self.dot(x + col, y + top, ACCENT);
        }
        self.rect(x, y, label.len() as u32 * CELL.0 + 3, CELL.1 + 1, BG);
        self.text(x + 2, y + 2, label, DIM, 1);
    }

    /// A tagged block: the tag on the left, two lines beside it.
    fn block(&mut self, y: u32, tag: &str, lines: [&[(String, u8)]; 2]) {
        self.rect(4, y, 30, 18, TAG);
        self.rect(4, y, 2, 18, ACCENT);
        self.text(9, y + 6, tag, ACCENT, 1);
        self.spans(39, y + 1, lines[0], 1);
        self.spans(39, y + 10, lines[1], 1);
    }

    /// A bar `frac` full in `c`.
    fn bar(&mut self, x: u32, y: u32, w: u32, h: u32, frac: f64, c: u8) {
        self.rect(x, y, w, h, GRID);
        self.rect(x, y, ((frac.clamp(0.0, 1.0) * f64::from(w)).round() as u32).min(w), h, c);
    }
}

/// The colour of a number against limits: [`WARN`] from `warn` on, [`BAD`] from `bad` on (for
/// a number that is worse lower, give `warn` over `bad`).
fn level(v: f64, warn: f64, bad: f64) -> u8 {
    let (warned, badly) = if warn <= bad { (v >= warn, v >= bad) } else { (v <= warn, v <= bad) };
    if badly {
        BAD
    } else if warned {
        WARN
    } else {
        TEXT_C
    }
}

/// What the box shows, as numbers (made twice a second).
#[derive(Clone, Default)]
struct View {
    fps: f64,
    /// Frames shown for each made (2 with frame generation).
    shown: f64,
    ms: f64,
    worst: f64,
    low1: f64,
    settings: String,
    vram: (f64, f64, f64),
    gpu_busy: f64,
    gpu_idle: f64,
    cpu: (f64, f64),
    submit: f64,
    wait_gpu: f64,
    ram: (f64, f64, f64, f64, f64),
    draws: f64,
    dropped: f64,
    up_mb: (f64, f64, f64),
    cost_us: f64,
}

fn s(text: impl Into<String>, c: u8) -> (String, u8) {
    (text.into(), c)
}

/// The box as palette indices.
fn canvas(v: &View, graphs: &[Vec<f32>]) -> Canvas {
    let mut c = Canvas::new();
    // The rim, two dots of lilac.
    c.rect(0, 0, W, 2, RIM_C);
    c.rect(0, H - 2, W, 2, RIM_C);
    c.rect(0, 0, 2, H, RIM_C);
    c.rect(W - 2, 0, 2, H, RIM_C);
    c.logo(5, 5);
    // The frame rate, large.
    let fps = format!("{:.0}", v.fps);
    let mut head = vec![s(fps, ACCENT), s(" REAL", TEXT_C)];
    if v.shown > 1.0 {
        head.extend([s(" / ", DIM), s(format!("{:.0}", v.fps * v.shown), ACCENT), s(" FG", TEXT_C)]);
    }
    c.spans(41, 6, &head, 2);
    c.spans(
        41,
        25,
        &[
            s("FRAME ", DIM),
            s(format!("{:.0}", v.ms), TEXT_C),
            s("  1% ", DIM),
            s(format!("{:.0}", v.low1), level(v.low1, 8.0, 5.0)),
            s("  MAX ", DIM),
            s(format!("{:.0}", v.worst), level(v.worst, 150.0, 300.0)),
        ],
        1,
    );
    c.text(5, 36, &v.settings, DIM, 1);
    c.graph(4, 47, W - 8, 30, graphs.first().map_or(&[][..], |g| g), "FPS  2 MIN");
    let gb = |b: f64| format!("{b:.1}");
    let (used, budget, shared) = v.vram;
    let vram_ratio = if budget > 0.0 { used / budget } else { 0.0 };
    c.block(
        81,
        "GPU",
        [
            &[s("VRAM ", DIM), s(format!("{}/{} GB", gb(used), gb(budget)), level(vram_ratio, 0.92, 0.99)), s("  SHARED ", DIM), s(gb(shared), TEXT_C)],
            &[s("BUSY ", DIM), s(format!("{:.1}", v.gpu_busy), TEXT_C), s("  IDLE BEHIND ", DIM), s(format!("{:.1}", v.gpu_idle), TEXT_C)],
        ],
    );
    let (game, pc) = v.cpu;
    c.block(
        101,
        "CPU",
        [
            &[s("GAME ", DIM), s(format!("{game:.0}%"), TEXT_C), s("  PC ", DIM), s(format!("{pc:.0}%"), level(pc, 88.0, 97.0))],
            &[s("PREP ", DIM), s(format!("{:.1}", v.submit), level(v.submit, 50.0, 80.0)), s("  WAIT GPU ", DIM), s(format!("{:.1}", v.wait_gpu), TEXT_C)],
        ],
    );
    c.bar(178, 102, 66, 5, pc / 100.0, if pc >= 97.0 { BAD } else if pc >= 88.0 { WARN } else { ACCENT });
    let (private, working, free, total, commit) = v.ram;
    c.block(
        121,
        "RAM",
        [
            &[s("USED ", DIM), s(format!("{} GB", gb(private)), TEXT_C), s("  FREE ", DIM), s(format!("{}/{:.0}", gb(free), total), level(free, 2.5, 1.0))],
            &[s("COMMIT LEFT ", DIM), s(gb(commit), level(commit, 4.0, 1.5)), s("  IN RAM ", DIM), s(gb(working), TEXT_C)],
        ],
    );
    c.block(
        141,
        "DRAW",
        [
            &[s("DRAWS ", DIM), s(format!("{:.0}", v.draws), TEXT_C), s("  DROPPED ", DIM), s(format!("{:.0}", v.dropped), level(v.dropped, 200.0, 1000.0))],
            &[s("MB UP ", DIM), s(format!("{:.0}", v.up_mb.0), TEXT_C), s("  TEX ", DIM), s(format!("{:.0}", v.up_mb.1), TEXT_C), s("  BACK ", DIM), s(format!("{:.0}", v.up_mb.2), TEXT_C)],
        ],
    );
    let small = (W - 8 - 8) / 3;
    for (i, label) in ["CPU", "RAM", "VRAM"].iter().enumerate() {
        let samples = graphs.get(i + 1).map_or(&[][..], |g| g);
        c.graph(4 + i as u32 * (small + 4), 162, small, 18, samples, label);
    }
    c.spans(5, 185, &[s("F3 HIDES  ", DIM), s(format!("PANEL {:.0} US", v.cost_us), DIM)], 1);
    c.text(W - 5 - 13 * CELL.0, 185, "LOWSPEC-HOUND", ACCENT, 1);
    c
}

/// A palette colour as a swap chain's format holds it; `None` for a format we do not paint.
fn colour_bytes(format: DXGI_FORMAT, [r, g, b]: [u8; 3]) -> Option<Vec<u8>> {
    let linear = |c: u8| {
        let c = f32::from(c) / 255.0;
        if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    };
    Some(match format {
        DXGI_FORMAT_R8G8B8A8_UNORM => vec![r, g, b, 0xFF],
        DXGI_FORMAT_B8G8R8A8_UNORM => vec![b, g, r, 0xFF],
        DXGI_FORMAT_R10G10B10A2_UNORM => {
            let ten = |c: u8| u32::from(c) * 1023 / 255;
            (ten(r) | ten(g) << 10 | ten(b) << 20 | 3 << 30).to_le_bytes().to_vec()
        }
        // scRGB: linear halves.
        DXGI_FORMAT_R16G16B16A16_FLOAT => [linear(r), linear(g), linear(b), 1.0].iter().flat_map(|v| half(*v).to_le_bytes()).collect(),
        _ => return None,
    })
}

/// A half of `v` (0 to 1).
fn half(v: f32) -> u16 {
    if v <= 0.0 {
        return 0;
    }
    let bits = v.to_bits();
    let exp = ((bits >> 23) & 0xff) as i32 - 127 + 15;
    if exp <= 0 {
        0
    } else if exp >= 31 {
        0x7c00
    } else {
        ((exp as u32) << 10 | ((bits >> 13) & 0x3ff)) as u16
    }
}

/// The box as rows of `pitch` bytes.
fn painted(view: &View, graphs: &[Vec<f32>], scale: u32, format: DXGI_FORMAT, pitch: usize) -> Option<Vec<u8>> {
    let palette: Vec<Vec<u8>> = PALETTE.iter().map(|c| colour_bytes(format, *c)).collect::<Option<_>>()?;
    let bytes = palette[0].len();
    let dots = canvas(view, graphs).dots;
    let (_, height) = size(scale);
    let mut out = vec![0; pitch * height as usize];
    for y in 0..H {
        let top = pitch * (y * scale) as usize;
        for x in 0..W {
            let colour = &palette[usize::from(dots[(y * W + x) as usize])];
            for i in 0..scale {
                let at = top + (x * scale + i) as usize * bytes;
                out[at..at + bytes].copy_from_slice(colour);
            }
        }
        for i in 1..scale as usize {
            out.copy_within(top..top + pitch, top + i * pitch);
        }
    }
    Some(out)
}

/// The counters read for it. They grow, and go back to 0 with the frame-rate
/// line (right behind a look of ours).
#[derive(Clone, Copy, Default)]
struct Counters([u64; COUNTERS]);

const COUNTERS: usize = 11;

impl Counters {
    fn now() -> Counters {
        use super::{CARD_CLOCK_US, COPY_BACK, PREPARING};
        // (The time spent recording is counted in diagnostics builds only.)
        #[cfg(feature = "diagnostics")]
        let recording = crate::copystat::peek(crate::copystat::C::RecordNs);
        #[cfg(not(feature = "diagnostics"))]
        let recording = 0;
        let get = |a: &std::sync::atomic::AtomicU64| a.load(Ordering::Relaxed);
        Counters([
            super::worked(),
            get(&CARD_CLOCK_US[0]),
            get(&CARD_CLOCK_US[1]),
            get(&CARD_CLOCK_US[2]),
            get(&PREPARING[3]),
            get(&COPY_BACK[0]),
            get(&COPY_BACK[1]),
            get(&crate::shadow::CARD_STATS[0]),
            crate::draw::dropped_now(),
            recording,
            crate::draw::drawn(),
        ])
    }

    /// What came since `before`, per frame.
    fn since(self, before: Counters, frames: f64) -> [f64; COUNTERS] {
        let mut out = [0.0; COUNTERS];
        for (i, out) in out.iter_mut().enumerate() {
            let (was, is) = (before.0[i], self.0[i]);
            *out = if is >= was { is - was } else { is } as f64 / frames;
        }
        out
    }
}

/// The process's memory in bytes: in physical memory, and committed
/// (private bytes). (copystat has its own, in diagnostics builds only.)
pub(crate) fn process_memory() -> (u64, u64) {
    use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    let mut c = PROCESS_MEMORY_COUNTERS {
        cb: size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
        ..Default::default()
    };
    // SAFETY: our own process and a sized structure.
    unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, c.cb) };
    (c.WorkingSetSize as u64, c.PagefileUsage as u64)
}

/// The PC's memory in bytes: physical free and in all, and what is left to
/// commit before the system's limit (RAM and page file).
pub(crate) fn pc_memory() -> (u64, u64, u64) {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    // SAFETY: plain data the call fills in.
    let mut m: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    m.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
    // SAFETY: a sized structure.
    unsafe { GlobalMemoryStatusEx(&mut m) };
    (m.ullAvailPhys, m.ullTotalPhys, m.ullAvailPageFile)
}

/// CPU time in 100 ns units: this process's (kernel and user), and the
/// whole PC's idle and busy-or-idle (kernel, which holds idle, and user).
pub(crate) fn cpu_times() -> (u64, u64, u64) {
    use windows_sys::Win32::Foundation::FILETIME;
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes, GetSystemTimes};
    let t = |f: FILETIME| (u64::from(f.dwHighDateTime) << 32) | u64::from(f.dwLowDateTime);
    let z = || FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
    let (mut created, mut exited, mut kernel, mut user) = (z(), z(), z(), z());
    // SAFETY: our own process; room for the answers.
    unsafe { GetProcessTimes(GetCurrentProcess(), &mut created, &mut exited, &mut kernel, &mut user) };
    let (mut idle, mut sys_kernel, mut sys_user) = (z(), z(), z());
    // SAFETY: room for the answers.
    unsafe { GetSystemTimes(&mut idle, &mut sys_kernel, &mut sys_user) };
    (t(kernel) + t(user), t(idle), t(sys_kernel) + t(sys_user))
}

/// The game's and the PC's CPU use in percent between two [`cpu_times`]
/// `seconds` apart on `cores` logical processors.
pub(crate) fn cpu_percent(before: (u64, u64, u64), now: (u64, u64, u64), seconds: f64, cores: f64) -> (f64, f64) {
    let ours = now.0.saturating_sub(before.0) as f64 / 1e7;
    let game = 100.0 * ours / (seconds * cores).max(1e-9);
    let (idle, all) = (now.1.saturating_sub(before.1) as f64, now.2.saturating_sub(before.2) as f64);
    let pc = if all > 0.0 { 100.0 * (all - idle) / all } else { 0.0 };
    (game.clamp(0.0, 100.0), pc.clamp(0.0, 100.0))
}

/// What the panel says of the PC beside the run's counters.
#[derive(Clone, Copy, Default)]
struct Pc {
    cpu_game: f64,
    cpu_pc: f64,
    free: u64,
    total: u64,
    commit_left: u64,
}

/// The settings this run has, in one short line (read once, from what the launcher set): the
/// console profile, DLSS's mode, frame generation and the texture quality; and the frames
/// shown for each made.
fn settings_line() -> &'static (String, f64) {
    static LINE: OnceLock<(String, f64)> = OnceLock::new();
    LINE.get_or_init(|| {
        let var = |name: &str| std::env::var(name).unwrap_or_default();
        let console = match crate::console::current() {
            crate::console::Console::SeriesS => "SERIES S",
            crate::console::Console::SeriesX => "SERIES X",
        };
        let dlss = if var("VICTORY_DLSS") == "1" {
            let mode = var("VICTORY_DLSS_MODE").to_uppercase();
            let short = match mode.as_str() {
                "BALANCED" => "BAL".to_owned(),
                "PERFORMANCE" => "PERF".to_owned(),
                "ULTRAPERFORMANCE" | "ULTRA_PERFORMANCE" => "ULTRA".to_owned(),
                "QUALITY" => "QUAL".to_owned(),
                other => other.chars().take(5).collect(),
            };
            format!("DLSS {short}")
        } else {
            "DLSS OFF".to_owned()
        };
        let (frames, shown) = if var("VICTORY_FSR_FRAMEGEN") == "1" {
            ("FSR3 2X", 2.0)
        } else if var("VICTORY_FRAMEGEN") == "1" {
            ("DLSS FG", 2.0)
        } else {
            ("FG OFF", 1.0)
        };
        let textures = match var("VICTORY_TEXTURE_SKIP_LEVELS").trim() {
            "" | "0" => "TEX FULL",
            _ => "TEX REDUCED",
        };
        (format!("{console}  {dlss}  {frames}  {textures}"), shown)
    })
}

/// The 1 % low of `times` (ms), in frames a second.
fn low1(times: &std::collections::VecDeque<f32>) -> f64 {
    if times.is_empty() {
        return 0.0;
    }
    let mut sorted: Vec<f32> = times.iter().copied().collect();
    sorted.sort_by(|a, b| a.total_cmp(b));
    let k = ((sorted.len() as f64 * 0.99) as usize).min(sorted.len() - 1);
    1e3 / f64::from(sorted[k]).max(0.001)
}

/// The numbers. `c`: [`Counters`] per frame, `ms` a frame's time, `worst` the longest frame's,
/// `cost` what this takes of a frame, in microseconds, `pc` the PC's CPU and memory.
fn view(c: &[f64; COUNTERS], ms: f64, worst: f64, low: f64, cost: f64, pc: Pc, host: &Host) -> View {
    let gb = |bytes: u64| bytes as f64 / (1u64 << 30) as f64;
    let (working, private) = process_memory();
    let [budget, used, _, shared] = host.video_memory().unwrap_or_default();
    let idle = (c[1] / 1e3).min(ms);
    let (settings, shown) = settings_line();
    View {
        fps: 1e3 / ms.max(0.001),
        shown: *shown,
        ms,
        worst,
        low1: low,
        settings: settings.clone(),
        vram: (gb(used), gb(budget), gb(shared)),
        gpu_busy: ms - idle,
        gpu_idle: c[2] / 1e3,
        cpu: (pc.cpu_game, pc.cpu_pc),
        submit: c[0] / 1e3,
        wait_gpu: c[3] / 1e3,
        ram: (gb(private), gb(working), gb(pc.free), gb(pc.total), gb(pc.commit_left)),
        draws: c[10],
        dropped: c[8],
        up_mb: (c[7] / 1e6, c[4] / 1e6, c[6] / 1e6),
        cost_us: cost,
    }
}

/// The buffers of a box that size and format.
struct Buffers {
    format: DXGI_FORMAT,
    scale: u32,
    pitch: u32,
    uploads: Vec<(ID3D12Resource, *mut u8)>,
    card: ID3D12Resource,
    /// The upload written last.
    turn: usize,
    /// It is not in the card's buffer yet.
    fresh: bool,
}

// SAFETY: free-threaded resources, and memory only written under the presenter's lock.
unsafe impl Send for Buffers {}

impl Buffers {
    fn new(host: &Host, format: DXGI_FORMAT, scale: u32) -> Option<Buffers> {
        let (width, height) = size(scale);
        let pitch = (width * colour_bytes(format, PALETTE[0])?.len() as u32).next_multiple_of(256);
        let bytes = u64::from(pitch) * u64::from(height);
        let uploads = (0..UPLOADS).map(|_| host.upload_buffer(bytes)).collect::<Option<Vec<_>>>()?;
        let heap = D3D12_HEAP_PROPERTIES {
            Type: D3D12_HEAP_TYPE_DEFAULT,
            ..Default::default()
        };
        let desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
            Width: bytes,
            Height: 1,
            DepthOrArraySize: 1,
            MipLevels: 1,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
            ..Default::default()
        };
        let mut card: Option<ID3D12Resource> = None;
        // SAFETY: plain creation of a buffer.
        unsafe {
            host.device
                .CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &desc, D3D12_RESOURCE_STATE_COMMON, None, &mut card)
                .ok()?;
        }
        Some(Buffers { format, scale, pitch, uploads, card: card?, turn: 0, fresh: false })
    }

    fn write(&mut self, view: &View, graphs: &[Vec<f32>]) {
        let Some(picture) = painted(view, graphs, self.scale, self.format, self.pitch as usize) else { return };
        self.turn = (self.turn + 1) % UPLOADS;
        // SAFETY: a mapped upload buffer of the picture's size, which the card read a second or more ago.
        unsafe { std::ptr::copy_nonoverlapping(picture.as_ptr(), self.uploads[self.turn].1, picture.len()) };
        self.fresh = true;
    }
}

/// The panel of a presenter.
pub(super) struct Panel {
    since: Instant,
    frames: u32,
    last: Instant,
    worst: f64,
    /// What this took since the last text.
    cost: Duration,
    before: Counters,
    view: Option<View>,
    changed: bool,
    buffers: Option<Buffers>,
    failed: bool,
    /// The graphs' samples, 0 to 1 of their scales ([`GRAPHS`]).
    history: Vec<Vec<f32>>,
    /// [`cpu_times`] at the last text, and when.
    cpu: Option<((u64, u64, u64), Instant)>,
    /// The last [`TIMES`] frame times, ms, for the 1 % low.
    times: std::collections::VecDeque<f32>,
}

impl Panel {
    pub(super) fn new() -> Panel {
        let now = Instant::now();
        Panel {
            since: now,
            frames: 0,
            last: now,
            worst: 0.0,
            cost: Duration::ZERO,
            before: Counters::default(),
            view: None,
            changed: false,
            buffers: None,
            failed: false,
            history: vec![Vec::new(); GRAPHS],
            cpu: None,
            times: std::collections::VecDeque::with_capacity(TIMES),
        }
    }

    /// The PC's numbers now, and a sample for each graph.
    fn sample(&mut self, fps: f64, host: &Host) -> Pc {
        let now = (cpu_times(), Instant::now());
        let cores = std::thread::available_parallelism().map_or(1, |n| n.get()) as f64;
        let (cpu_game, cpu_pc) = match self.cpu.replace(now) {
            Some((before, at)) => cpu_percent(before, now.0, (now.1 - at).as_secs_f64(), cores),
            None => (0.0, 0.0),
        };
        let (free, total, commit_left) = pc_memory();
        let (_, private) = process_memory();
        let [budget, used, ..] = host.video_memory().unwrap_or_default();
        let ratio = |a: u64, b: u64| if b == 0 { 0.0 } else { a as f32 / b as f32 };
        let samples = [(fps / 30.0) as f32, (cpu_game / 100.0) as f32, ratio(private, total), ratio(used, budget)];
        for (graph, sample) in self.history.iter_mut().zip(samples) {
            if graph.len() == HISTORY {
                graph.remove(0);
            }
            graph.push(sample);
        }
        Pc { cpu_game, cpu_pc, free, total, commit_left }
    }

    /// A frame was presented; `line`: the counters go back to 0 right behind
    /// this call. (Not shown it asks for the key's state and no more.)
    pub(super) fn frame(&mut self, line: bool) {
        if pressed() {
            shown().fetch_xor(true, Ordering::Relaxed);
        }
        if !shown().load(Ordering::Relaxed) {
            self.frames = 0;
            return;
        }
        let now = Instant::now();
        if self.frames == 0 && now - self.last > 2 * EVERY {
            // (Shown from here on.)
            (self.since, self.last, self.worst, self.before) = (now, now, 0.0, Counters::now());
            self.frames = 0;
        }
        self.frames += 1;
        let interval = (now - self.last).as_secs_f64() * 1e3;
        self.worst = self.worst.max(interval);
        if self.times.len() == TIMES {
            self.times.pop_front();
        }
        self.times.push_back(interval as f32);
        self.last = now;
        let elapsed = now - self.since;
        if elapsed < EVERY && !(line && elapsed * 2 >= EVERY) {
            return;
        }
        let Some(host) = super::host() else { return };
        let frames = f64::from(self.frames);
        let counters = Counters::now();
        let c = counters.since(self.before, frames);
        self.before = counters;
        let cost = self.cost.as_secs_f64() * 1e6 / frames;
        let ms = elapsed.as_secs_f64() * 1e3 / frames;
        let pc = self.sample(1e3 / ms.max(0.001), host);
        self.view = Some(view(&c, ms, self.worst, low1(&self.times), cost, pc, host));
        self.changed = true;
        (self.since, self.frames, self.worst) = (now, 0, 0.0);
        self.cost = now.elapsed();
    }

    /// Records the copy of the box onto `back`, a buffer of the swap chain of
    /// that size and format in the state to be copied into.
    pub(super) fn draw(
        &mut self,
        host: &Host,
        list: &HostList,
        back: &ID3D12Resource,
        (width, height): (u32, u32),
        format: DXGI_FORMAT,
    ) {
        if !shown().load(Ordering::Relaxed) || self.view.is_none() || self.failed {
            return;
        }
        let began = Instant::now();
        // Not the title's: the frame recorder leaves it out.
        #[cfg(feature = "diagnostics")]
        let _ours = crate::replay::record::unrecorded();
        let scale = scale(height);
        if self.buffers.as_ref().is_none_or(|b| (b.format, b.scale) != (format, scale)) {
            // (What the card may still read stays: a picture's size changes once or twice in a run.)
            std::mem::forget(self.buffers.take());
            self.buffers = Buffers::new(host, format, scale);
            self.failed = self.buffers.is_none();
            self.changed = true;
        }
        let Some(buffers) = &mut self.buffers else { return };
        if std::mem::take(&mut self.changed) {
            if let Some(view) = &self.view {
                buffers.write(view, &self.history);
            }
        }
        let (w, h) = size(scale);
        let list = &list.list;
        // SAFETY: an open list and live resources; the box lies within both.
        unsafe {
            if std::mem::take(&mut buffers.fresh) {
                list.CopyResource(&buffers.card, &buffers.uploads[buffers.turn].0);
                list.ResourceBarrier(&[transition(
                    &buffers.card,
                    D3D12_RESOURCE_STATE_COPY_DEST,
                    D3D12_RESOURCE_STATE_COPY_SOURCE,
                )]);
            }
            let from = D3D12_TEXTURE_COPY_LOCATION {
                pResource: std::mem::transmute_copy(&buffers.card),
                Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                    PlacedFootprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
                        Offset: 0,
                        Footprint: D3D12_SUBRESOURCE_FOOTPRINT {
                            Format: format,
                            Width: w,
                            Height: h,
                            Depth: 1,
                            RowPitch: buffers.pitch,
                        },
                    },
                },
            };
            let to = D3D12_TEXTURE_COPY_LOCATION {
                pResource: std::mem::transmute_copy(back),
                Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 },
            };
            let part = D3D12_BOX {
                left: 0,
                top: 0,
                front: 0,
                right: w.min(width),
                bottom: h.min(height),
                back: 1,
            };
            list.CopyTextureRegion(&to, 0, 0, 0, &from, Some(&part));
        }
        self.cost += began.elapsed();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every character the lines use has its own picture, and no two look
    /// alike.
    #[test]
    fn characters_differ() {
        let used: Vec<u8> = (b'0'..=b'9').chain(b'A'..=b'Z').chain(*b"./-%: ").collect();
        for (i, a) in used.iter().enumerate() {
            assert_ne!(glyph(*a), glyph(b'#'), "{} has a picture", *a as char);
            assert!(glyph(*a).iter().all(|row| row >> GLYPH.0 == 0));
            for b in &used[i + 1..] {
                assert_ne!(glyph(*a), glyph(*b), "{} {}", *a as char, *b as char);
            }
        }
    }

    fn sample_view() -> View {
        View {
            fps: 11.8,
            shown: 2.0,
            ms: 84.7,
            worst: 149.0,
            low1: 6.5,
            settings: "SERIES S  DLSS BAL  FSR3 2X  TEX REDUCED".to_owned(),
            vram: (6.6, 7.0, 5.2),
            gpu_busy: 55.0,
            gpu_idle: 24.8,
            cpu: (72.0, 91.0),
            submit: 58.3,
            wait_gpu: 1.9,
            ram: (20.9, 8.1, 0.8, 15.9, 15.5),
            draws: 6410.0,
            dropped: 183.0,
            up_mb: (23.0, 15.0, 2.0),
            cost_us: 173.0,
        }
    }

    fn sample_graphs() -> Vec<Vec<f32>> {
        (0..GRAPHS)
            .map(|g| (0..HISTORY).map(|i| (0.35 + 0.1 * g as f32 + 0.15 * ((i as f32 + g as f32 * 7.0) / 9.0).sin()).clamp(0.0, 1.0)).collect())
            .collect()
    }

    #[test]
    fn a_box_is_painted() {
        let view = sample_view();
        for scale in [1, 2, 4] {
            let (width, height) = size(scale);
            let pitch = (width * 4).next_multiple_of(256) as usize;
            let picture = painted(&view, &sample_graphs(), scale, DXGI_FORMAT_B8G8R8A8_UNORM, pitch).unwrap();
            assert_eq!(picture.len(), pitch * height as usize);
            let at = |x: u32, y: u32| picture[y as usize * pitch + x as usize * 4..][..4].to_vec();
            let bgra = |[r, g, b]: [u8; 3]| vec![b, g, r, 0xFF];
            // The rim is lilac, inside it the dark ground, and the logo's darkest shade where its
            // left horn begins (dot 6, 0 of the logo at 5, 5).
            assert_eq!(at(0, 0), bgra(PALETTE[usize::from(RIM_C)]));
            assert_eq!(at(3 * scale, 3 * scale), bgra(PALETTE[usize::from(BG)]));
            assert_eq!(at((5 + 6) * scale, 5 * scale), bgra(PALETTE[usize::from(LOGO[0])]));
        }
        assert!(painted(&view, &[], 1, DXGI_FORMAT_R16G16B16A16_FLOAT, 4096).is_some());
        assert!(painted(&view, &[], 1, DXGI_FORMAT_R10G10B10A2_UNORM, 4096).is_some());
    }

    #[test]
    fn limits_colour_the_numbers() {
        assert_eq!(level(0.5, 2.5, 1.0), BAD);
        assert_eq!(level(2.0, 2.5, 1.0), WARN);
        assert_eq!(level(4.0, 2.5, 1.0), TEXT_C);
        assert_eq!(level(99.0, 88.0, 97.0), BAD);
        assert_eq!(level(50.0, 88.0, 97.0), TEXT_C);
        let times: std::collections::VecDeque<f32> = (0..100).map(|i| if i == 50 { 200.0 } else { 80.0 }).collect();
        // The slowest of 100 is their 1 %: 200 ms, 5 a second.
        assert!((low1(&times) - 5.0).abs() < 0.01);
    }

    /// The box as a BMP, for a look (`VICTORY_PANEL_PREVIEW=<file>`).
    #[test]
    #[ignore = "writes a picture to look at"]
    fn preview() {
        let Some(path) = std::env::var_os("VICTORY_PANEL_PREVIEW") else { return };
        let scale = 2;
        let (w, h) = size(scale);
        let pitch = (w * 4) as usize;
        let picture = painted(&sample_view(), &sample_graphs(), scale, DXGI_FORMAT_B8G8R8A8_UNORM, pitch).unwrap();
        let data = w * h * 4;
        let mut bmp = Vec::new();
        bmp.extend(b"BM");
        bmp.extend((54 + data).to_le_bytes());
        bmp.extend([0u8; 4]);
        bmp.extend(54u32.to_le_bytes());
        bmp.extend(40u32.to_le_bytes());
        bmp.extend((w as i32).to_le_bytes());
        bmp.extend((-(h as i32)).to_le_bytes());
        bmp.extend(1u16.to_le_bytes());
        bmp.extend(32u16.to_le_bytes());
        bmp.extend([0u8; 24]);
        bmp.extend(&picture);
        std::fs::write(path, bmp).unwrap();
    }

    #[test]
    fn counters_that_went_back_to_nothing_count_from_there() {
        let (mut a, mut b) = (Counters::default(), Counters::default());
        (a.0[0], b.0[0]) = (10, 30);
        (a.0[1], b.0[1]) = (50, 20);
        let c = b.since(a, 10.0);
        assert_eq!((c[0], c[1]), (2.0, 2.0));
    }
}
