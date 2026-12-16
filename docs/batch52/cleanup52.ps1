$ErrorActionPreference = 'Continue'
$home = 'C:\Users\Pongo'
$files = @('pre52.ps1','install52.ps1','launch52.ps1','do52.ps1','ram52.ps1','cleanup52.ps1',
 'oasis-shot.py','oasis-act.py','oasis-wheel.py','oasis-wheel52.py','oasis-ram.py',
 'oasis-drag2.py','oasis-hover.py','oasis-dbl52.py','oasis-rec52.py',
 'Oasis.exe','oasis-updater.exe','WebView2Loader.dll','np',
 'home52.bmp','play52.bmp','seek52.bmp','home2-52.bmp','queue52.bmp','qscroll52.bmp',
 'qscroll2-52.bmp','qtop52.bmp','queue2-52.bmp','drag52.bmp','nphide52.bmp','npshow52.bmp',
 'qclose52.bmp','npnarrow52.bmp','npnarrow2-52.bmp','npdbl52.bmp','play2-52.bmp',
 'seekdrag52.bmp','qpscroll52.bmp','qpdrag52.bmp','final52.bmp')
foreach ($f in $files) {
  $p = Join-Path $home $f
  if (Test-Path $p) { Remove-Item $p -Force; Write-Output ("removed " + $f) }
}
if (Test-Path "$home\rec52") { Remove-Item "$home\rec52" -Recurse -Force; Write-Output "removed rec52 folder" }
if (Test-Path "$home\rec52.log") { Remove-Item "$home\rec52.log" -Force; Write-Output "removed rec52.log" }
Write-Output "--- leftover .ps1/.py/.bmp/.log in home (should be none of mine) ---"
Get-ChildItem $home -File | Where-Object { $_.Extension -in @('.ps1','.py','.bmp','.log') } | ForEach-Object { Write-Output ($_.Name) }
Write-Output "--- conhost/powershell/cmd SessionId 1 (sesudah) ---"
Get-CimInstance Win32_Process -Filter "SessionId=1" | Where-Object { $_.Name -in @('conhost.exe','powershell.exe','cmd.exe','pwsh.exe') } | ForEach-Object { Write-Output ($_.Name + " " + $_.ProcessId + " parent=" + $_.ParentProcessId) }
$p = Get-Process Oasis -ErrorAction SilentlyContinue
if ($p) { Write-Output ("OASIS-RUNNING id=" + $p.Id + " session=" + $p.SessionId + " start=" + $p.StartTime) } else { Write-Output "OASIS-NOT-RUNNING" }
Write-Output "CLEANUP-52-DONE"
