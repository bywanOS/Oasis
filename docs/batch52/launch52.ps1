$ErrorActionPreference = 'Continue'
$dir = 'C:\Users\Pongo\Oasis'
$t = (Get-Date).AddMinutes(1).ToString('HH:mm')
schtasks /Delete /TN OasisLaunch52 /F 2>$null | Out-Null
schtasks /Create /TN OasisLaunch52 /TR "$dir\Oasis.exe" /SC ONCE /ST $t /IT /RL LIMITED /F
Write-Output "launch scheduled $t"
Start-Sleep -Seconds 75
$p = Get-Process Oasis -ErrorAction SilentlyContinue
if ($p) { Write-Output ("RUNNING id=" + $p.Id + " session=" + $p.SessionId + " start=" + $p.StartTime) } else { Write-Output "NOT-RUNNING" }
schtasks /Delete /TN OasisLaunch52 /F 2>$null | Out-Null
Write-Output "LAUNCH-52-DONE"
