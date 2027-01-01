# PixelPerch her acilista calistirir; tekrar calismasi bir sey bozmaz.
$hedef = "$env:LOCALAPPDATA\Adada"
$ortam = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Environment', $true)
$path = [string]$ortam.GetValue('Path', '', 'DoNotExpandEnvironmentNames')
$ilk = ($path -split ';') -notcontains $hedef
if ($ilk) {
    $ortam.SetValue('Path', (($path.TrimEnd(';'), $hedef | Where-Object { $_ }) -join ';'), 'ExpandString')
    # Yeni PATH'i acik programlara duyurur
    [Environment]::SetEnvironmentVariable('ADADA_YENI', $null, 'User')
}

# Bu islem Bypass ile calisir; kalici ilke kapsam kapsam okunur
$ilke = 'Restricted'
foreach ($kapsam in 'MachinePolicy', 'UserPolicy', 'CurrentUser', 'LocalMachine') {
    $deger = Get-ExecutionPolicy -Scope $kapsam
    if ($deger -ne 'Undefined') { $ilke = "$deger"; break }
}

# Ilke izin vermiyorsa profile dokunulmaz, yoksa her acilista hata cikar
$klasorler = @()
if ($ilke -in 'RemoteSigned', 'Unrestricted', 'Bypass') { $klasorler += 'WindowsPowerShell' }
if (Get-Command pwsh -ErrorAction SilentlyContinue) { $klasorler += 'PowerShell' }

$satir = 'if (Test-Path "$env:LOCALAPPDATA\Adada\kanca.ps1") { . "$env:LOCALAPPDATA\Adada\kanca.ps1" }  # Adada'
$belgeler = [Environment]::GetFolderPath('MyDocuments')
foreach ($klasor in $klasorler) {
    $profil = "$belgeler\$klasor\Microsoft.PowerShell_profile.ps1"
    if (-not (Test-Path $profil)) { New-Item $profil -ItemType File -Force | Out-Null }
    if (-not (Select-String -Path $profil -SimpleMatch 'kanca.ps1' -Quiet)) { Add-Content $profil "`r`n$satir" }
}

if ($ilk) {
    & "$hedef\adada.ps1" 'Script bildirimleri hazır' 'Yeni açtığın terminallerde adada komutu kullanılabilir' 'Adada'
}
