# money_reg_fix.ps1 - sistema i percorsi di Money 2000 in HKLM.
#
# L'installazione personalizzata ha lasciato nei valori la stringa letterale
# "@@ROOT@@": Money la legge come percorso, non trova le proprie risorse e
# all'avvio mostra "Money potrebbe funzionare in modo non corretto" per poi
# uscire. Lo script:
#   1. esporta la chiave in un .reg di backup (ripristinabile con doppio clic);
#   2. sostituisce @@ROOT@@ con la radice vera dell'installazione;
#   3. imposta Path ed ExePath sulla cartella System.
#
# Uso (da PowerShell elevato):
#   powershell -ExecutionPolicy Bypass -File tools\money_reg_fix.ps1 -Root "C:\Money2000"
param(
    [string]$Root = "C:\Money2000",
    [string]$Backup = ""
)
$ErrorActionPreference = "Stop"
$key = "HKLM:\SOFTWARE\WOW6432Node\Microsoft\Money\8.0"
if (-not (Test-Path $key)) { throw "chiave assente: $key" }
if (-not $Backup) {
    $dir = Join-Path $PSScriptRoot "..\dataset\mny"
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    $Backup = Join-Path $dir "hklm_money_prima.reg"
}
& reg.exe export "HKLM\SOFTWARE\WOW6432Node\Microsoft\Money\8.0" $Backup /y | Out-Null
Write-Output "backup: $Backup"

$props = Get-ItemProperty -Path $key
$cambiati = 0
foreach ($p in $props.PSObject.Properties) {
    if ($p.Name -like "PS*") { continue }
    if ($p.Value -is [string] -and $p.Value -like "*@@ROOT@@*") {
        $nuovo = $p.Value -replace [regex]::Escape("@@ROOT@@"), $Root
        Set-ItemProperty -Path $key -Name $p.Name -Value $nuovo
        $cambiati++
    }
}
Set-ItemProperty -Path $key -Name "Path" -Value (Join-Path $Root "System")
Set-ItemProperty -Path $key -Name "ExePath" -Value (Join-Path $Root "System\MSMONEY.EXE")
Set-ItemProperty -Path $key -Name "MoneyPath" -Value ($Root + "\")
Set-ItemProperty -Path $key -Name "MoneySystem" -Value ($Root + "\")
Write-Output "valori con @@ROOT@@ corretti: $cambiati"

# Verifica: nessun valore deve contenere ancora @@ROOT@@.
$resto = (Get-ItemProperty -Path $key).PSObject.Properties |
    Where-Object { $_.Name -notlike "PS*" -and $_.Value -is [string] -and $_.Value -like "*@@ROOT@@*" }
if ($resto) { Write-Output "ATTENZIONE: restano @@ROOT@@ in $($resto.Name -join ', ')" }
else { Write-Output "nessun @@ROOT@@ residuo" }
