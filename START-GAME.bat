@echo off
title Driver San Francisco
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0mod\tools\start-game.ps1"
if errorlevel 1 pause
