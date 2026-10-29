@echo off
setlocal
cd /d "%~dp0"
if exist "%LOCALAPPDATA%\Programs\Money2000\System\MSMONEY.EXE" (
    start "" "%LOCALAPPDATA%\Programs\Money2000\System\MSMONEY.EXE"
    exit /b 0
)
if exist "dist\MSMONEY.EXE" (
    start "" "dist\MSMONEY.EXE"
    exit /b 0
)
if exist "target\release\shell_native.exe" (
    start "" "target\release\shell_native.exe"
    exit /b 0
)
echo Eseguibile non trovato.
echo Eseguire prima BUILD_RELEASE.bat.
pause
exit /b 1
