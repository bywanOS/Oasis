$ErrorActionPreference = 'Continue'
$tr = $args -join ' '
$t = (Get-Date).AddMinutes(1).ToString('HH:mm')
schtasks /Delete /TN OasisDo48 /F 2>$null | Out-Null
schtasks /Create /TN OasisDo48 /TR $tr /SC ONCE /ST $t /IT /RL LIMITED /F | Out-Null
Write-Output "task scheduled $t : $tr"
Start-Sleep -Seconds 75
schtasks /Delete /TN OasisDo48 /F 2>$null | Out-Null
Write-Output "done"
