# Uzun süren PowerShell komutları bitince adaya bildirim gönderir.
if (-not $global:AdadaOncekiPrompt) {
    $global:AdadaOncekiPrompt = $function:prompt
    $global:AdadaSonId = (Get-History -Count 1).Id
    $global:AdadaEsikSaniye = 10
    function global:prompt {
        $basarili = $?
        $h = Get-History -Count 1
        if ($h -and $h.Id -ne $global:AdadaSonId) {
            $global:AdadaSonId = $h.Id
            $sure = ($h.EndExecutionTime - $h.StartExecutionTime).TotalSeconds
            if ($sure -ge $global:AdadaEsikSaniye) {
                $baslik = if ($basarili) { 'Komut tamamlandı' } else { 'Komut hata verdi' }
                $komut = ($h.CommandLine -split "`n")[0].Trim()
                # Komut satırındaki parola vb. görünmesin diye yalnızca ilk sözcük
                $komut = ($komut -split '\s+')[0]
                & "$env:LOCALAPPDATA\Adada\adada.ps1" $baslik ("{0} ({1:N0} sn)" -f $komut, $sure) 'PowerShell'
            }
        }
        & $global:AdadaOncekiPrompt
    }
}
