$hedef = "$env:LOCALAPPDATA\Adada"
$belgeler = [Environment]::GetFolderPath('MyDocuments')
foreach ($klasor in 'WindowsPowerShell', 'PowerShell') {
    $profil = "$belgeler\$klasor\Microsoft.PowerShell_profile.ps1"
    if (-not (Test-Path $profil)) { continue }
    # Dosyanin kendi kodlamasi korunur
    $okur = [IO.StreamReader]::new($profil, [Text.Encoding]::GetEncoding(28591), $true)
    $metin = $okur.ReadToEnd(); $kodlama = $okur.CurrentEncoding; $okur.Close()
    $yeni = $metin -replace '(?m)^.*Adada\\kanca\.ps1.*(\r?\n|$)', ''
    if ($yeni -ne $metin) { [IO.File]::WriteAllText($profil, $yeni, $kodlama) }
}
$ortam = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Environment', $true)
$path = [string]$ortam.GetValue('Path', '', 'DoNotExpandEnvironmentNames')
$ortam.SetValue('Path', (($path -split ';' | Where-Object { $_ -ne $hedef }) -join ';'), 'ExpandString')
Remove-Item $hedef -Recurse -Force
