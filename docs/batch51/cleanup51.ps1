$ErrorActionPreference = 'Continue'
$home = 'C:\Users\Pongo'
$files = @('pre51.ps1','install51.ps1','launch51.ps1','do51.ps1','ram51.ps1','cleanup51.ps1',
 'oasis-shot.py','oasis-act.py','oasis-wheel.py','oasis-wheel51.py','oasis-ram.py',
 'oasis-drag2.py','oasis-hover.py','oasis-dbl51.py','oasis-rec51.py',
 'Oasis.exe','oasis-updater.exe','WebView2Loader.dll','np',
 'home51.bmp','play51.bmp','seek51.bmp','home2-51.bmp','queue51.bmp','qscroll51.bmp',
 'qscroll2-51.bmp','qtop51.bmp','queue2-51.bmp','drag51.bmp','nphide51.bmp','npshow51.bmp',
 'qclose51.bmp','npnarrow51.bmp','npnarrow2-51.bmp','npdbl51.bmp','play2-51.bmp',
 'seekdrag51.bmp','qpscroll51.bmp','qpdrag51.bmp','final51.bmp')
foreach ($f in $files) {
  $p = Join-Path $home $f
  if (Test-Path $p) { Remove-Item $p -Force; Write-Output ("removed " + $f) }
}
if (Test-Path "$home\rec51") { Remove-Item "$home\rec51" -Recurse -Force; Write-Output "removed rec51 folder" }
if (Test-Path "$home\rec51.log") { Remove-Item "$home\rec51.log" -Force; Write-Output "removed rec51.log" }
Write-Output "--- leftover .ps1/.py/.bmp/.log in home (should be none of mine) ---"
Get-ChildItem $home -File | Where-Object { $_.Extension -in @('.ps1','.py','.bmp','.log') } | ForEach-Object { Write-Output ($_.Name) }
Write-Output "--- conhost/powershell/cmd SessionId 1 (sesudah) ---"
Get-CimInstance Win32_Process -Filter "SessionId=1" | Where-Object { $_.Name -in @('conhost.exe','powershell.exe','cmd.exe','pwsh.exe') } | ForEach-Object { Write-Output ($_.Name + " " + $_.ProcessId + " parent=" + $_.ParentProcessId) }
$p = Get-Process Oasis -ErrorAction SilentlyContinue
if ($p) { Write-Output ("OASIS-RUNNING id=" + $p.Id + " session=" + $p.SessionId + " start=" + $p.StartTime) } else { Write-Output "OASIS-NOT-RUNNING" }
Write-Output "CLEANUP-51-DONE"
