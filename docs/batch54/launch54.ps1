$ErrorActionPreference = 'Continue'
$dir = 'C:\Users\Pongo\Oasis'
$t = (Get-Date).AddMinutes(1).ToString('HH:mm')
try { schtasks /Delete /TN OasisLaunch54 /F 2>$null | Out-Null } catch { Write-Output "delete old launch task skipped" }
schtasks /Create /TN OasisLaunch54 /TR "$dir\Oasis.exe" /SC ONCE /ST $t /IT /RL LIMITED /F
Write-Output "launch scheduled $t"
Start-Sleep -Seconds 75
$p = Get-Process Oasis -ErrorAction SilentlyContinue
if ($p) { Write-Output ("RUNNING id=" + $p.Id + " session=" + $p.SessionId + " start=" + $p.StartTime) } else { Write-Output "NOT-RUNNING" }
try { schtasks /Delete /TN OasisLaunch54 /F 2>$null | Out-Null } catch { Write-Output "delete launch task skipped" }
Write-Output "LAUNCH-54-DONE"
