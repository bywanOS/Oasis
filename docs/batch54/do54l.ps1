$ErrorActionPreference = 'Continue'
# do54.ps1 <script.py> [args...]  — jalankan pythonw sesi 1 via schtasks, tanpa console
# Contoh: powershell -File do54.ps1 oasis-shot.py home54.bmp
$py = '"C:\Users\Pongo\AppData\Local\Programs\Python\Python312\pythonw.exe"'
$tr = $py + ' C:\Users\Pongo\' + ($args -join ' ')
$t = (Get-Date).AddMinutes(1).ToString('HH:mm')
try { schtasks /Delete /TN OasisDo54 /F 2>$null | Out-Null } catch { Write-Output 'delete task skipped' }
schtasks /Create /TN OasisDo54 /TR $tr /SC ONCE /ST $t /IT /RL LIMITED /F | Out-Null
Write-Output "task scheduled $t : $tr"
Start-Sleep -Seconds 150
try { schtasks /Delete /TN OasisDo54 /F 2>$null | Out-Null } catch { Write-Output 'delete task skipped' }
Write-Output "done"
