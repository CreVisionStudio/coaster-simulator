@echo off
setlocal EnableExtensions DisableDelayedExpansion
pushd "%~dp0" || goto missing
if not exist ".\coaster-operator.exe" goto missing
if not exist ".\data\park.bin" goto missing
if not exist ".\data\font.otf" goto missing
if /i "%~n0"=="start-dx12" set "WGPU_BACKEND=dx12"
if not defined RUST_BACKTRACE set "RUST_BACKTRACE=1"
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
if /i not "%WGPU_BACKEND%"=="dx12" echo For DirectX 12, copy this file to start-dx12.cmd and run that copy.
pause
exit /b %rc%

:missing
echo Extract the entire ZIP before starting. Keep this file beside coaster-operator.exe and the data folder.
pause
exit /b 2
