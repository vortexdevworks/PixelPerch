# Downloads Helsinki-NLP/opus-mt-mul-en (other languages -> English).
# Run from the folder that holds pixelperch.exe's "data" folder, or pass -Data.
param([string]$Data = ".\app\data")
$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"
$dir = Join-Path $Data "model-mul-en"
New-Item -ItemType Directory -Force $dir | Out-Null
foreach ($f in "config.json", "vocab.json", "source.spm", "pytorch_model.bin") {
    Write-Host "Downloading $f ..."
    Invoke-WebRequest "https://huggingface.co/Helsinki-NLP/opus-mt-mul-en/resolve/main/$f" -OutFile (Join-Path $dir "$f.part")
    Move-Item -Force (Join-Path $dir "$f.part") (Join-Path $dir $f)
}
Write-Host "Done: $dir"
