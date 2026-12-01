# money_reg_fix2.ps1 - seconda passata sui percorsi di Money 2000.
#
# La prima passata ha corretto i valori della chiave 8.0, ma resta il gruppo
# ExtDLLs: 26 sottochiavi con DLLPath = "@@ROOT@@\mp*.dll". Le DLL stanno
# nella cartella System, mentre i dati (Guide, Banks, Moneyfs.chm) stanno nella
# radice: i due segnaposto vogliono due valori diversi.
#
# Uso (PowerShell elevato):
#   powershell -ExecutionPolicy Bypass -File tools\money_reg_fix2.ps1 -Root "C:\Money2000"
param(
    [string]$Root = "C:\Money2000",
    [string]$Backup = ""
)
$ErrorActionPreference = "Stop"
$base = "HKLM:\SOFTWARE\WOW6432Node\Microsoft\Money"
$system = Join-Path $Root "System"
if (-not $Backup) {
    $dir = Join-Path $PSScriptRoot "..\dataset\mny"
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    $Backup = Join-Path $dir "hklm_money_intera_prima.reg"
}
& reg.exe export "HKLM\SOFTWARE\WOW6432Node\Microsoft\Money" $Backup /y | Out-Null
Write-Output "backup: $Backup"

$cambiati = 0
# ExtDLLs: le DLL stanno in System.
$ext = Join-Path $base "ExtDLLs"
if (Test-Path $ext) {
    Get-ChildItem $ext | ForEach-Object {
        $p = Get-ItemProperty -Path $_.PSPath
        if ($p.DLLPath -like "*@@ROOT@@*") {
            $nuovo = $p.DLLPath -replace [regex]::Escape("@@ROOT@@"), $system
            Set-ItemProperty -Path $_.PSPath -Name "DLLPath" -Value $nuovo
            $cambiati++
        }
    }
}
# MoneySystem e il percorso di registrazione: anche questi sono in System.
foreach ($chiave in @((Join-Path $base ""), (Join-Path $base "8.0\Registration"))) {
    if (-not (Test-Path $chiave)) { continue }
    $p = Get-ItemProperty -Path $chiave
    foreach ($nome in @("MoneySystem", "Path")) {
        $v = $p.$nome
        if ($v -is [string] -and $v -like "*@@ROOT@@*") {
            $nuovo = $v -replace [regex]::Escape("@@ROOT@@"), $system
            Set-ItemProperty -Path $chiave -Name $nome -Value $nuovo
            $cambiati++
        }
    }
}
Write-Output "valori corretti: $cambiati"

$resto = & reg.exe query "HKLM\SOFTWARE\WOW6432Node\Microsoft\Money" /s 2>$null | Select-String "@@ROOT@@"
if ($resto) { Write-Output "ATTENZIONE: restano @@ROOT@@"; $resto | Select-Object -First 5 }
else { Write-Output "nessun @@ROOT@@ residuo" }
