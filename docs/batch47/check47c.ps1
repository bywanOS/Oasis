$ErrorActionPreference = 'Continue'
$b = Get-Item 'C:\Users\Pongo\drag47.bmp' -ErrorAction SilentlyContinue
if ($b) { Write-Output ("drag47.bmp len=" + $b.Length + " time=" + $b.LastWriteTime) } else { Write-Output "drag47.bmp MISSING" }
$p = Get-Process Oasis -ErrorAction SilentlyContinue
if ($p) { Write-Output ("proc id=" + $p.Id + " session=" + $p.SessionId) } else { Write-Output "proc=none" }
$j = Get-Content "$env:APPDATA\Oasis\settings.json" -Raw | ConvertFrom-Json
Write-Output ("timeline_style=" + $j.timeline_style)
Write-Output ("auth_sha=" + (Get-FileHash "$env:APPDATA\Oasis\auth.bin" -Algorithm SHA256).Hash)
Write-Output ("conhost=" + ((Get-Process conhost -ErrorAction SilentlyContinue | Where-Object { $_.SessionId -eq 1 } | Select-Object -ExpandProperty Id) -join ','))
