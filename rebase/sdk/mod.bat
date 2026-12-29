@echo off
rem Tools for mods: mod.bat new "My mod", mod.bat check, mod.bat cars ... Without words: help. How to: docs/SDK.md
rem ReDSF is a program with a window, so what it says goes through a file: then this one waits for it and passes on whether it went well
setlocal
set "exe="
for %%d in ("%~dp0..\engine\target\release\" "%~dp0..\" "%~dp0") do if exist "%%~dReDSF.exe" set "exe=%%~dReDSF.exe"
if not defined exe (echo Put this file beside ReDSF.exe & exit /b 1)
set "out=%TEMP%\redsf-mod-%RANDOM%.txt"
"%exe%" --mod %* > "%out%" 2>&1
set "code=%ERRORLEVEL%"
type "%out%"
del "%out%"
exit /b %code%
