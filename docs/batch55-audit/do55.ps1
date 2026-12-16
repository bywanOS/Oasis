$ErrorActionPreference = 'Continue'
$py = '"C:\Users\Pongo\AppData\Local\Programs\Python\Python312\pythonw.exe"'
$tr = $py + ' C:\Users\Pongo\AppData\Local\Temp\oasis-audit55\' + ($args -join ' ')
$t = (Get-Date).AddMinutes(1).ToString('HH:mm')
try { schtasks /Delete /TN OasisDo55 /F 2>$null | Out-Null } catch { Write-Output 'delete task skipped' }
schtasks /Create /TN OasisDo55 /TR $tr /SC ONCE /ST $t /IT /RL LIMITED /F | Out-Null
Write-Output "task scheduled $t : $tr"
Start-Sleep -Seconds 75
try { schtasks /Delete /TN OasisDo55 /F 2>$null | Out-Null } catch { Write-Output 'delete task skipped' }
Write-Output "done"
