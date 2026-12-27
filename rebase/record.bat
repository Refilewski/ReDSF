@echo off
title Driver San Francisco - recording physics
chcp 65001 >nul
python "%~dp0physics\record.py"
echo.
pause
