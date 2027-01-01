# PixelPerch erken baslatma (Winlogon\Userinit). Yonetici PowerShell gerekir.
# Ac:    .\erken-baslatma.ps1 -Exe "C:\...\pixelperch.exe"
# Kapat: .\erken-baslatma.ps1 -Kapat
param([string]$Exe, [switch]$Kapat)
#Requires -RunAsAdministrator
$ErrorActionPreference = 'Stop'
$key = 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon'
$old = (Get-ItemProperty $key).Userinit
# Windows'un kendi girdileri korunur, yalnizca bizimki cikarilir.
$parts = @($old -split ',' | Where-Object { $_.Trim() -and $_ -notmatch 'pixelperch' })
if (-not ($parts -match 'userinit\.exe')) { throw "Userinit beklenmedik: $old" }
if (-not $Kapat) {
    if (-not $Exe -or -not (Test-Path $Exe -PathType Leaf)) { throw "-Exe ile pixelperch.exe yolunu ver." }
    $full = (Resolve-Path $Exe).Path
    if ($full.Contains(',')) { throw "Yolda virgul olamaz." }
    $parts += "`"$full`" --startup --early"
    Set-Content "$PSScriptRoot\userinit-yedek.txt" $old
}
Set-ItemProperty $key Userinit (($parts -join ',') + ',')
# Onceki basarisiz denemenin kilidini kaldir.
if ($Exe) { Remove-Item (Join-Path (Split-Path $full) 'data\early-start.guard') -ErrorAction SilentlyContinue }
"Userinit: " + (Get-ItemProperty $key).Userinit
