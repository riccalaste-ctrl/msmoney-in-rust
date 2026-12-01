# rigenera_dataset.ps1 - rigenera dataset, archivio e QIF da zero.
#
# Un solo comando, senza passaggi manuali:
#   1. tools\genera_dataset.py  -> dataset\archivio_completo.json
#   2. cargo run --bin dataset  -> dataset\archivio_completo.db + dataset\qif\*.qif
#
# Il passaggio successivo (il file .mny) richiede Microsoft Money aperto e il
# dialogo di importazione: vedi tools\money_session.py e tools\money_filedlg.py.
#
# Uso:
#   powershell -ExecutionPolicy Bypass -File tools\rigenera_dataset.ps1
$ErrorActionPreference = "Stop"
$radice = Split-Path -Parent $PSScriptRoot
Push-Location $radice
try {
    python tools\genera_dataset.py
    if ($LASTEXITCODE -ne 0) { throw "genera_dataset.py ha fallito" }
    rustup run stable-x86_64-pc-windows-gnu cargo run --quiet --bin dataset
    if ($LASTEXITCODE -ne 0) { throw "cargo run --bin dataset ha fallito" }
    Write-Output "rigenerato: dataset\archivio_completo.json, .db e dataset\qif\*.qif"
}
finally {
    Pop-Location
}
