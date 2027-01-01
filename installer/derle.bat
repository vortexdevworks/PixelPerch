@echo off
rem PixelPerch.iss ile ayni klasorde durmali. Cikti: ..\dist\setup.exe
setlocal
cd /d "%~dp0"

if not exist "PixelPerch.iss" (
    echo HATA: PixelPerch.iss bulunamadi. Bu dosya onunla ayni klasorde olmali.
    goto :hata
)
if not exist "..\app\pixelperch.exe" (
    echo HATA: ..\app\pixelperch.exe bulunamadi. Once programi derle.
    goto :hata
)

set "ISCC="
for %%D in (
    "%ProgramFiles%\Inno Setup 7"
    "%ProgramFiles(x86)%\Inno Setup 7"
    "%LocalAppData%\Programs\Inno Setup 7"
) do if not defined ISCC if exist "%%~D\ISCC.exe" set "ISCC=%%~D\ISCC.exe"
if not defined ISCC for /f "delims=" %%I in ('where ISCC.exe 2^>nul') do if not defined ISCC set "ISCC=%%I"
if not defined ISCC (
    echo HATA: ISCC.exe bulunamadi. Inno Setup 7.1.1 veya daha yenisini kur.
    goto :hata
)

if exist "..\dist\setup.exe" del /f /q "..\dist\setup.exe"
if exist "..\dist\setup.exe" (
    echo HATA: Eski dist\setup.exe silinemedi. Acik olabilir, kapatip tekrar dene.
    goto :hata
)

"%ISCC%" "/O%~dp0..\dist" "PixelPerch.iss"
if errorlevel 1 (
    echo.
    echo HATA: Derleme basarisiz. Yukaridaki mesajlara bak.
    goto :hata
)

echo.
"%SystemRoot%\System32\ie4uinit.exe" -show
echo Tamam: dist\setup.exe
pause
exit /b 0

:hata
pause
exit /b 1
