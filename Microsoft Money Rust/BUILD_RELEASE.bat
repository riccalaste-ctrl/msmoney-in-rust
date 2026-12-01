@echo off
setlocal
cd /d "%~dp0"

echo == Toolchain GNU (evita il link.exe di Git/MSVC) ==
rustup run stable-x86_64-pc-windows-gnu cargo --version >nul 2>&1
if errorlevel 1 (
    echo Toolchain stable-x86_64-pc-windows-gnu non installata.
    echo Eseguire: rustup toolchain install stable-x86_64-pc-windows-gnu
    pause
    exit /b 1
)

echo == Test ==
rustup run stable-x86_64-pc-windows-gnu cargo test
if errorlevel 1 (
    echo Test falliti: build interrotta.
    pause
    exit /b 1
)

echo == Build release (programma + setup) ==
rustup run stable-x86_64-pc-windows-gnu cargo build --release --bins
if errorlevel 1 (
    echo Build fallita.
    pause
    exit /b 1
)

if not exist "dist" mkdir "dist"
rem Il prodotto e il guscio nativo: l'app egui resta solo come riferimento di
rem confronto e non entra piu nel pacchetto (PIANO_1_1.md, Fase 1).
copy /y "target\release\shell_native.exe" "dist\CIFRA.EXE" >nul
if exist "dist\MSMONEY.EXE" del "dist\MSMONEY.EXE"
if exist "dist\Money2000Rust.exe" del "dist\Money2000Rust.exe"
if exist "dist\Money2000-Setup-*.exe" del "dist\Money2000-Setup-*.exe"
if exist "dist\Moneyfs.chm" del "dist\Moneyfs.chm"
copy /y "target\release\setup.exe" "dist\Setup.exe" >nul
rem Nessun archivio di esempio nel pacchetto: chi installa usa i propri.

echo == Installer a file singolo ==
python tools\make_installer.py --setup "dist\Setup.exe" ^
  --file "CIFRA.EXE=dist\CIFRA.EXE"
if errorlevel 1 (
    echo Creazione dell'installer fallita.
    pause
    exit /b 1
)

echo.
echo Creato: dist\Cifra-Setup-*.exe (un solo file da distribuire)
echo Oppure: dist\Setup.exe accanto al programma (installazione da cartella)
echo Installazione: dist\Cifra-Setup-*.exe --silent
echo Avvio: menu Start dopo l'installazione.
pause
