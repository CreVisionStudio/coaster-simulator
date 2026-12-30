@echo off
setlocal EnableExtensions DisableDelayedExpansion
pushd "%~dp0" || goto missing
if not exist ".\coaster-operator.exe" goto missing
if not exist ".\data\park.bin" goto missing
if not exist ".\data\font.otf" goto missing
if /i "%~n0"=="start-dx12" set "WGPU_BACKEND=dx12"
if /i "%~n0"=="start-compat" (
    set "WGPU_BACKEND=dx12"
    set "COASTER_COMPAT=1"
    set "COASTER_PROFILE=1"
    set "COASTER_DIAGNOSTICS=1"
    if not defined COASTER_QUALITY set "COASTER_QUALITY=balanced"
)
if not defined RUST_BACKTRACE set "RUST_BACKTRACE=1"
set "COASTER_LOGGED=1"
set "log=%TEMP%\MochiCoaster-%RANDOM%-%RANDOM%.log"
echo Loading Mochi Coaster Operator. The first launch may take some time.
echo Log: "%log%"
".\coaster-operator.exe" %* >"%log%" 2>&1
set "rc=%errorlevel%"
popd
if "%rc%"=="0" exit /b 0
echo Game exited with code %rc%.
if exist "%log%" type "%log%"
echo Log: "%log%"
if "%rc%"=="-1073741515" echo A DLL is missing. Check Microsoft Visual C++ Redistributable x64.
if "%rc%"=="-1073741819" echo Access violation ^(0xC0000005^). Check the graphics driver and save the log above.
if /i not "%~n0"=="start-compat" if exist "start-compat.cmd" echo For compatibility mode, try start-compat.cmd.
pause
exit /b %rc%

:missing
echo Extract the entire ZIP before starting. Keep this file beside coaster-operator.exe and the data folder.
pause
exit /b 2
