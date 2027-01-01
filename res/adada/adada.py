import base64
import os
import subprocess


def _adada_gonder(title, message, app):
    """Windows bildirimi gönderir; ada bunu okur. Başarılıysa True."""
    script = '$ErrorActionPreference = \'Stop\'\n$app = if ($env:ADADA_APP) { $env:ADADA_APP } else { \'Script\' }\n$id = \'Adada.\' + ($app -replace \'[^A-Za-z0-9]\', \'\')\n$key = "HKCU:\\Software\\Classes\\AppUserModelId\\$id"\nif (-not (Test-Path $key)) { New-Item $key -Force | Out-Null }\nSet-ItemProperty $key DisplayName $app\n[Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime] | Out-Null\n[Windows.Data.Xml.Dom.XmlDocument, Windows.Data.Xml.Dom.XmlDocument, ContentType = WindowsRuntime] | Out-Null\n$xml = New-Object Windows.Data.Xml.Dom.XmlDocument\n$xml.LoadXml(\'<toast><visual><binding template="ToastGeneric"><text/><text/></binding></visual></toast>\')\n$t = $xml.GetElementsByTagName(\'text\')\n$t.Item(0).AppendChild($xml.CreateTextNode([string]$env:ADADA_TITLE)) | Out-Null\n$t.Item(1).AppendChild($xml.CreateTextNode([string]$env:ADADA_TEXT)) | Out-Null\n[Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier($id).Show([Windows.UI.Notifications.ToastNotification]::new($xml))\n'
    env = dict(os.environ, ADADA_APP=str(app), ADADA_TITLE=str(title), ADADA_TEXT=str(message))
    exe = os.path.join(os.environ.get("SystemRoot", r"C:\Windows"),
                       "System32", "WindowsPowerShell", "v1.0", "powershell.exe")
    try:
        result = subprocess.run(
            [exe, "-NoProfile", "-NonInteractive", "-EncodedCommand",
             base64.b64encode(script.encode("utf-16-le")).decode("ascii")],
            env=env, stdin=subprocess.DEVNULL, capture_output=True,
            timeout=15, creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0))
        return result.returncode == 0
    except (OSError, subprocess.SubprocessError):
        return False


def bildir(baslik, mesaj="", uygulama="Python"):
    return _adada_gonder(baslik, mesaj, uygulama)
