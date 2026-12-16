$ErrorActionPreference = 'Continue'
$p = Get-Process Oasis -ErrorAction SilentlyContinue
if ($p) { Write-Output ("proc id=" + $p.Id + " session=" + $p.SessionId + " start=" + $p.StartTime) } else { Write-Output "proc=none" }
Write-Output ("exe_sha=" + (Get-FileHash 'C:\Users\Pongo\Oasis\Oasis.exe' -Algorithm SHA256).Hash)
Write-Output ("helper_sha=" + (Get-FileHash 'C:\Users\Pongo\Oasis\oasis-updater.exe' -Algorithm SHA256).Hash)
Write-Output ("dll_sha=" + (Get-FileHash 'C:\Users\Pongo\Oasis\WebView2Loader.dll' -Algorithm SHA256).Hash)
$ev = Get-WinEvent -FilterHashtable @{LogName='Application'; StartTime=(Get-Date).AddMinutes(-30)} -ErrorAction SilentlyContinue | Where-Object { $_.Message -match 'Oasis' } | Select-Object -First 5 TimeCreated, Id, LevelDisplayName, Message
if ($ev) { $ev | ForEach-Object { Write-Output ($_.TimeCreated.ToString() + " id=" + $_.Id + " " + $_.LevelDisplayName + " " + ($_.Message -replace '\r?\n',' | ')) } } else { Write-Output "no oasis events last 30min" }
Write-Output ("auth_sha=" + (Get-FileHash "$env:APPDATA\Oasis\auth.bin" -Algorithm SHA256).Hash)
Write-Output ("conhost=" + ((Get-Process conhost -ErrorAction SilentlyContinue | Where-Object { $_.SessionId -eq 1 } | Select-Object -ExpandProperty Id) -join ','))
