@echo off
rem Kullanim: adada-calistir <komut>   ornek: adada-calistir ping -n 20 localhost
call %*
set "KOD=%errorlevel%"
if "%KOD%"=="0" (set "SONUC=Komut tamamlandi") else (set "SONUC=Komut hata verdi: %KOD%")
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0adada.ps1" -Baslik "%SONUC%" -Mesaj "%~n1" -Uygulama CMD
exit /b %KOD%
