param([string]$Baslik = 'Bildirim', [string]$Mesaj = '', [string]$Uygulama = 'Script')
$env:ADADA_TITLE = $Baslik; $env:ADADA_TEXT = $Mesaj; $env:ADADA_APP = $Uygulama
$ErrorActionPreference = 'Stop'
$app = if ($env:ADADA_APP) { $env:ADADA_APP } else { 'Script' }
$id = 'Adada.' + ($app -replace '[^A-Za-z0-9]', '')
$key = "HKCU:\Software\Classes\AppUserModelId\$id"
if (-not (Test-Path $key)) { New-Item $key -Force | Out-Null }
Set-ItemProperty $key DisplayName $app
[Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime] | Out-Null
[Windows.Data.Xml.Dom.XmlDocument, Windows.Data.Xml.Dom.XmlDocument, ContentType = WindowsRuntime] | Out-Null
$xml = New-Object Windows.Data.Xml.Dom.XmlDocument
$xml.LoadXml('<toast><visual><binding template="ToastGeneric"><text/><text/></binding></visual></toast>')
$t = $xml.GetElementsByTagName('text')
$t.Item(0).AppendChild($xml.CreateTextNode([string]$env:ADADA_TITLE)) | Out-Null
$t.Item(1).AppendChild($xml.CreateTextNode([string]$env:ADADA_TEXT)) | Out-Null
[Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier($id).Show([Windows.UI.Notifications.ToastNotification]::new($xml))
