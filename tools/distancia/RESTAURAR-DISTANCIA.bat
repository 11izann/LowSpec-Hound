@echo off
title Restaurar distancia original
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0distancia.ps1" -Restaurar
echo.
pause
