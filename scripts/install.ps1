# Builds a release and copies it to this project's app folder.
# It does not install. All temp and build files stay in the project's folder.
param()
$ErrorActionPreference = 'Stop'

# C++ tools: an installed Visual Studio 2026 is used as it is. If it lacks the
# tools they are added to it. Build Tools is installed only when there is none.
$installer = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer"
function Find-VS([string[]]$Need = @()) {
    if (Test-Path "$installer\vswhere.exe") {
        $ask = @('-latest', '-products', '*', '-version', '[18.0,)', '-property', 'installationPath')
        if ($Need) { $ask += @('-requires') + $Need }
        & "$installer\vswhere.exe" $ask
    }
}
$tools = 'Microsoft.VisualStudio.Component.VC.Tools.x86.x64'
$sdk = "${env:ProgramFiles(x86)}\Windows Kits\10\Lib\*\um\x64\kernel32.lib"
if (-not ((Find-VS $tools) -and (Test-Path $sdk))) {
    $add = "--add $tools --add Microsoft.VisualStudio.Component.Windows11SDK.26100 --passive --norestart"
    $vsPath = Find-VS
    if ($vsPath) {
        Write-Host "Adding the C++ tools to $vsPath..."
        $run = Start-Process "$installer\setup.exe" -ArgumentList "modify --installPath `"$vsPath`" $add" -Verb RunAs -Wait -PassThru
    } else {
        Write-Host 'Installing Visual Studio Build Tools...'
        $boot = Join-Path $env:TEMP 'vs_buildtools.exe'
        $ProgressPreference = 'SilentlyContinue'
        [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
        Invoke-WebRequest -Uri 'https://aka.ms/vs/stable/vs_buildtools.exe' -OutFile $boot -UseBasicParsing
        $sign = Get-AuthenticodeSignature $boot
        if ($sign.Status -ne 'Valid' -or $sign.SignerCertificate.Subject -notmatch 'O=Microsoft Corporation') { throw 'the download is not signed by Microsoft' }
        $run = Start-Process $boot -ArgumentList "--wait $add" -Verb RunAs -Wait -PassThru
    }
    if ($run.ExitCode -eq 3010) { Write-Warning 'Restart the PC, then run this again.' }
    elseif ($run.ExitCode -ne 0) { Write-Warning "Visual Studio installer ended with code $($run.ExitCode)." }
    if (-not (Find-VS $tools)) { throw 'The C++ tools are not installed.' }
}
$root = Split-Path $PSScriptRoot -Parent
$env:TEMP = Join-Path $root '.tmp'; $env:TMP = $env:TEMP
# The owner's Rust; elsewhere the usual one is used.
if (Test-Path 'E:\Rust\cargo\bin') {
    $env:RUSTUP_HOME = 'E:\Rust\rustup'; $env:CARGO_HOME = 'E:\Rust\cargo'
    $env:Path = "E:\Rust\cargo\bin;$env:Path"
}
New-Item -ItemType Directory -Force $env:TEMP | Out-Null

Push-Location $root
try {
    . (Join-Path $PSScriptRoot 'small.ps1')
    Build-Small x86_64-pc-windows-msvc
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }
} finally { Pop-Location }

# Only build: nothing is installed or started.
$appDir = Join-Path $root 'app'
New-Item -ItemType Directory -Force $appDir | Out-Null
Copy-Item (Join-Path $root 'target\x86_64-pc-windows-msvc\release\pixelperch.exe') $appDir -Force
# An official update would overwrite this changed version.
$config = Join-Path $appDir 'data\config.toml'
if (-not (Test-Path $config)) {
    New-Item -ItemType Directory -Force (Split-Path $config) | Out-Null
    Set-Content $config "[general]`r`nupdates = false" -Encoding Ascii
}
Write-Host "Built $appDir\pixelperch.exe"
