$exe='C:\Users\Pongo\Oasis\Oasis.exe'
Write-Output ("exe_len=" + (Get-Item $exe).Length)
Write-Output ("exe_sha=" + (Get-FileHash $exe -Algorithm SHA256).Hash)
$p = Get-Process Oasis -ErrorAction SilentlyContinue
if ($p) { Write-Output ("proc_id=" + $p.Id + " session=" + $p.SessionId + " start=" + $p.StartTime) } else { Write-Output "proc=none" }
Write-Output ("auth_sha=" + (Get-FileHash "$env:APPDATA\Oasis\auth.bin" -Algorithm SHA256).Hash)
$j = Get-Content "$env:APPDATA\Oasis\settings.json" -Raw | ConvertFrom-Json
Write-Output ("timeline_style=" + $j.timeline_style)
Write-Output ("detail_view=" + $j.detail_view)
Write-Output ("conhost=" + ((Get-Process conhost -ErrorAction SilentlyContinue | Where-Object { $_.SessionId -eq 1 } | Select-Object -ExpandProperty Id) -join ','))
