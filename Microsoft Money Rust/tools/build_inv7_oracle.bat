@echo off
setlocal
set "ROOT=%~dp0.."
call "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars32.bat" >nul
if not exist "%ROOT%\target\oracle" mkdir "%ROOT%\target\oracle"
cl /nologo /O2 /Fe:"%ROOT%\target\oracle\inv7_oracle.exe" "%ROOT%\tools\inv7_oracle.c"
exit /b %errorlevel%
