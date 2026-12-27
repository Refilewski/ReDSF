@echo off
title ReDSF
chcp 65001 >nul
if not exist "%~dp0engine\target\release\ReDSF.exe" powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0engine\build.ps1"
if errorlevel 1 (pause & exit /b 1)
start "" "%~dp0engine\target\release\ReDSF.exe"
