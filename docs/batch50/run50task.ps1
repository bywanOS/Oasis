$ErrorActionPreference = 'Continue'
$tn = $args[0]; $ps1 = $args[1]
$t = (Get-Date).AddMinutes(1).ToString('HH:mm')
schtasks /Delete /TN $tn /F 2>&1 | Out-Null
schtasks /Create /TN $tn /TR "powershell -NoProfile -ExecutionPolicy Bypass -File C:\Users\Pongo\$ps1" /SC ONCE /ST $t /IT /RL LIMITED /F
Write-Output ("scheduled " + $t + " " + $tn + " " + $ps1)
Start-Sleep -Seconds 75
schtasks /Delete /TN $tn /F 2>&1 | Out-Null
Write-Output "done"
