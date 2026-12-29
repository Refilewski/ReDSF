@echo off
title Driver San Francisco - straight into the save
chcp 65001 >nul
python "%~dp0compare\story.py"
if errorlevel 1 pause
