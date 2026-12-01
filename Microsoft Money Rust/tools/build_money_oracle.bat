@echo off
rem Costruisce l'oracolo generico dei calcoli (32 bit) accanto a inv7_oracle.exe.
rem Serve un toolchain x86: le DLL originali di Money 2000 sono a 32 bit.
setlocal
set "ROOT=%~dp0.."
set "VCVARS=C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars32.bat"
if not exist "%VCVARS%" goto no_toolchain
call "%VCVARS%" >nul
if not exist "%ROOT%\target\oracle" mkdir "%ROOT%\target\oracle"
cl /nologo /O2 /Fe:"%ROOT%\target\oracle\money_oracle.exe" "%ROOT%\tools\money_oracle.c" oleaut32.lib ole32.lib
exit /b %errorlevel%

:no_toolchain
echo Toolchain x86 non trovato: %VCVARS%
echo Installare Visual Studio Build Tools con il carico Desktop C++ x86.
exit /b 2
