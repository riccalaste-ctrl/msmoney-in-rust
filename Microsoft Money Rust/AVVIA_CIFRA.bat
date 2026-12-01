@echo off
setlocal
cd /d "%~dp0"
if exist "%LOCALAPPDATA%\Programs\Cifra\System\CIFRA.EXE" (
    start "" "%LOCALAPPDATA%\Programs\Cifra\System\CIFRA.EXE"
    exit /b 0
)
if exist "dist\CIFRA.EXE" (
    start "" "dist\CIFRA.EXE"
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
