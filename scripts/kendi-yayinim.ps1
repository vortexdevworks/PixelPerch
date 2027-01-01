# PixelPerch: guncellemeleri kendi deponuzdan alacak sekilde hazirlar.
# Bu dosyayi PixelPerch klasorunun icindeki scripts klasorune koyun.
#   powershell -ExecutionPolicy Bypass -File scripts\kendi-yayinim.ps1 -Depo kullanici/depo
param([Parameter(Mandatory)][ValidatePattern('^[\w.-]+/[\w.-]+$')][string]$Depo)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$mod = Join-Path $root 'src\update\mod.rs'
if (-not (Test-Path $mod)) { throw 'src\update\mod.rs yok: betik scripts klasorunde olmali.' }

# 1) Adresler (guncelleme, proje sayfasi, puanlama)
foreach ($f in $mod, (Join-Path $root 'src\rating.rs')) {
    $t = [IO.File]::ReadAllText($f)
    [IO.File]::WriteAllText($f, $t.Replace('github.com/Rover1218/PixelPerch', "github.com/$Depo"))
}
if (-not [IO.File]::ReadAllText($mod).Contains("github.com/$Depo/releases/latest/download/")) {
    throw 'Guncelleme adresi degismedi; src\update\mod.rs dosyasini kontrol edin.'
}

# 2) Kendi imza anahtariniz (varsa ayni anahtar kullanilir)
$keys = Join-Path (Split-Path $root) 'PixelPerch-Keys'
& (Join-Path $PSScriptRoot 'make-keys.ps1') -Keys $keys

# 3) Testlerdeki ornek imzayi da kendi anahtarinizla yenile
$tmp = Join-Path ([IO.Path]::GetTempPath()) ([Guid]::NewGuid())
New-Item -ItemType Directory $tmp | Out-Null
try {
    [IO.File]::WriteAllText("$tmp\x", 'not a program')
    & (Join-Path $PSScriptRoot 'sign-update.ps1') -File "$tmp\x" -Version '0.0.1' -Out "$tmp\x.json" -Keys $keys
    $json = [IO.File]::ReadAllText("$tmp\x.json").Trim()
    $offer = Join-Path $root 'src\update\offer.rs'
    $t = [IO.File]::ReadAllText($offer)
    $re = [regex]'pub const SIGNED: &str = r#".*?"#;'
    if (-not $re.IsMatch($t)) { throw 'offer.rs icinde SIGNED satiri bulunamadi.' }
    [IO.File]::WriteAllText($offer, $re.Replace($t, "pub const SIGNED: &str = r#`"$json`"#;", 1))
} finally { Remove-Item -Recurse -Force $tmp }

Write-Host "Hazir. Depo: $Depo"
Write-Host "Ozel anahtar: $keys  (yedekleyin, paylasmayin, depoya koymayin)"
