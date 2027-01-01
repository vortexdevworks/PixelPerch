@echo off
cd /d "%~dp0"
if exist "E:\Rust\cargo\bin\cargo.exe" goto derle
set "PATH=%PATH%;%USERPROFILE%\.cargo\bin"
where cargo >nul 2>nul
if not errorlevel 1 goto derle
echo Rust kuruluyor...
where winget >nul 2>nul
if errorlevel 1 echo winget bulunamadi. Rust'i elle kurun: https://rustup.rs & pause & exit /b 1
winget install -e --id Rustlang.Rustup --accept-package-agreements --accept-source-agreements
rustup default stable-msvc
where cargo >nul 2>nul
if errorlevel 1 echo Rust kurulamadi: https://rustup.rs & pause & exit /b 1

:derle
echo PixelPerch aciksa kapatiliyor...
powershell -NoProfile -Command "Get-CimInstance Win32_Process | Where-Object { $_.Name -eq 'pixelperch.exe' -and $_.CommandLine -notmatch '--watchdog' } | ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }; Start-Sleep 3; Get-Process pixelperch -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue; Start-Sleep 1"
powershell -NoProfile -Command "$p = Join-Path $PWD 'src\taskbar\shortcuts.rs'; $s = [IO.File]::ReadAllText($p); $n = [regex]::Replace($s, 'if !run_desktop\(\) \{[^}]*send_keys_checked\(&KEYS_DESKTOP\);\s*\}', 'let sent = send_keys_checked(&KEYS_DESKTOP); if sent.inserted != sent.requested { let _ = run_desktop(); }'); if ($n -ne $s) { [IO.File]::WriteAllText($p, $n) } elseif (-not $s.Contains('let sent = send_keys_checked(&KEYS_DESKTOP)')) { exit 1 }"
if errorlevel 1 echo Masaustunu goster duzeltmesi uygulanamadi. & pause & exit /b 1
echo Eski derleme ciktilari temizleniyor...
if exist "app\pixelperch.exe" del /f /q "app\pixelperch.exe"
if exist "app\pixelperch.exe" echo PixelPerch acik. Tepsi simgesinden kapatip tekrar deneyin. & pause & exit /b 1
if exist "dist\pixelperch.exe" del /f /q "dist\pixelperch.exe"
if exist "dist\pixelperch.exe" echo dist icindeki PixelPerch acik. Kapatip tekrar deneyin. & pause & exit /b 1
if exist "dist" rmdir /s /q "dist"
if exist "target" rmdir /s /q "target"
if exist ".tmp" rmdir /s /q ".tmp"
if exist "installer\output" rmdir /s /q "installer\output"
echo PixelPerch derleniyor...
powershell -NoProfile -ExecutionPolicy Bypass -File "scripts\install.ps1"
if errorlevel 1 echo PixelPerch derlenemedi. & pause & exit /b 1
mkdir "dist"
copy /y "app\pixelperch.exe" "dist\pixelperch.exe" >nul
if errorlevel 1 echo pixelperch.exe kopyalanamadi. & pause & exit /b 1

echo Hazir: %CD%\dist\pixelperch.exe
pause
exit /b 0
