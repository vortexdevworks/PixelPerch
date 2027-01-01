# Downloads the models that translate notifications, one folder per language:
# <DataDir>\model-en-<code>. DataDir is the "data" folder next to pixelperch.exe.
#
#   powershell -ExecutionPolicy Bypass -File scripts\model.ps1 -Lang tr
#   powershell -ExecutionPolicy Bypass -File scripts\model.ps1 -Lang all
#
# Each model is a few hundred MB. Models by Helsinki-NLP (OPUS-MT) and, for
# Japanese, staka/fugumt-en-ja (CC BY-SA 4.0); see each model's page for its licence.
param(
    [string]$Lang = "tr",
    [string]$DataDir = (Join-Path $PSScriptRoot "..\app\data")
)
$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

# code = model, and the target token for models that speak several languages.
$models = [ordered]@{
    "tr"    = @("Helsinki-NLP/opus-mt-tc-big-en-tr", "")
    "de"    = @("Helsinki-NLP/opus-mt-en-de", "")
    "fr"    = @("Helsinki-NLP/opus-mt-en-fr", "")
    "es"    = @("Helsinki-NLP/opus-mt-en-es", "")
    "pt-BR" = @("Helsinki-NLP/opus-mt-tc-big-en-pt", ">>pob<<")
    "ru"    = @("Helsinki-NLP/opus-mt-en-ru", "")
    "zh-CN" = @("Helsinki-NLP/opus-mt-en-zh", ">>cmn_Hans<<")
    "zh-TW" = @("Helsinki-NLP/opus-mt-en-zh", ">>cmn_Hant<<")
    "ja"    = @("staka/fugumt-en-ja", "")
    "ko"    = @("Helsinki-NLP/opus-mt-tc-big-en-ko", "")
    "hi"    = @("Helsinki-NLP/opus-mt-en-hi", "")
    "vi"    = @("Helsinki-NLP/opus-mt-en-vi", "")
    "he"    = @("Helsinki-NLP/opus-mt-en-he", "")
}

function Get-ModelFile($repo, $name, $folder) {
    $target = Join-Path $folder $name
    if (Test-Path $target) { return }
    $part = "$target.part"
    Write-Host "  $name"
    Invoke-WebRequest -UseBasicParsing -Uri "https://huggingface.co/$repo/resolve/main/$name" -OutFile $part
    Move-Item $part $target -Force
}

$wanted = if ($Lang -eq "all") { @($models.Keys) } else { @($Lang) }
$failed = @()
foreach ($code in $wanted) {
    if (-not $models.Contains($code)) { throw "No model for '$code'. Choose: all, $($models.Keys -join ', ')" }
    $repo, $token = $models[$code]
    $folder = Join-Path $DataDir "model-en-$code"
    New-Item -ItemType Directory -Force $folder | Out-Null
    Write-Host "$code : $repo"
    try {
        foreach ($name in "config.json", "vocab.json", "source.spm") { Get-ModelFile $repo $name $folder }
        if (-not (Test-Path (Join-Path $folder "model.safetensors"))) {
            try { Get-ModelFile $repo "pytorch_model.bin" $folder }
            catch { Get-ModelFile $repo "model.safetensors" $folder }
        }
        if ($token) { Set-Content -Path (Join-Path $folder "prefix.txt") -Value $token -Encoding ascii }
    } catch {
        Write-Warning "$code : $($_.Exception.Message)"
        $failed += $code
    }
}
if ($failed) { Write-Warning "Not downloaded: $($failed -join ', ')"; exit 1 }
Write-Host "Done."
