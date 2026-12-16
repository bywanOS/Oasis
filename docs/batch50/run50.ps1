$ErrorActionPreference = 'Continue'
$tr = $args -join ' '
$t = (Get-Date).AddMinutes(1).ToString('HH:mm')
schtasks /Delete /TN OasisRun50 /F 2>$null | Out-Null
schtasks /Create /TN OasisRun50 /TR $tr /SC ONCE /ST $t /IT /RL LIMITED /F
Write-Output "task scheduled $t : $tr"
Start-Sleep -Seconds 75
schtasks /Delete /TN OasisRun50 /F 2>$null | Out-Null
Write-Output "done"
