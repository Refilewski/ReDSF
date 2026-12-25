@echo off
title Driver San Francisco - silnik w Rust
chcp 65001 >nul
if not exist "%~dp0m6\target\release\dsf.exe" powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0m6\build.ps1"
if errorlevel 1 (pause & exit /b 1)
start "" "%~dp0m6\target\release\dsf.exe"
