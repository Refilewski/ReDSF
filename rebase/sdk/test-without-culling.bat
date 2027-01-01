@echo off
rem For issue 8 (the driver stops on an Intel UHD 630): starts the ReDSF.exe beside this file without the culling on the graphics card, with the detailed log and without the question about safe options.
rem Nothing stays switched: the variables are gone when ReDSF is closed. The file .part only says that the photos of the cars were cut off; without it they are tried again.
setlocal
cd /d "%~dp0"
if not exist "%~dp0ReDSF.exe" (echo ReDSF.exe is not in this folder. Put this file beside ReDSF.exe and start it again. & pause & exit /b 1)
set "DSF_NO_CULL=1"
set "DSF_DETAIL=1"
set "DSF_SAFE=0"
del /q "car-colours-*.part" 2>nul
echo ReDSF runs with DSF_NO_CULL=%DSF_NO_CULL%. Please leave this window open.
"%~dp0ReDSF.exe"
set "log="
for /f "delims=" %%f in ('dir /b /a-d /o-d "logs\*_window_*.log" 2^>nul') do if not defined log set "log=%%f"
if not defined log (echo There is no log in the folder "logs". & pause & exit /b 1)
findstr /c:"DSF_NO_CULL=1" "logs\%log%" >nul || (echo The setting did not reach ReDSF: %log% & pause & exit /b 1)
echo Please send this file: logs\%log%
if not defined DSF_ASIDE (explorer /select,"%~dp0logs\%log%" & pause)
exit /b 0
