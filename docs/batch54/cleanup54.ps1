$ErrorActionPreference = 'Continue'
$home = 'C:\Users\Pongo'
$files = @('pre54.ps1','install54.ps1','launch54.ps1','do54.ps1','do54l.ps1','ram54.ps1','cleanup54.ps1',
 'oasis-shot.py','oasis-act.py','oasis-ram.py','oasis-seq54.py','oasis-rec54.py',
 'oasis-verify54.py','oasis-verify54b.py','oasis-verify54c.py','oasis-verify54d.py','oasis-verify54e.py',
 'oasis-verify54f.py','oasis-verify54g.py','oasis-verify54h.py','oasis-verify54i.py',
 'oasis-verify54.log','oasis-verify54b.log','oasis-verify54c.log','oasis-verify54d.log','oasis-verify54e.log',
 'oasis-verify54f.log','oasis-verify54g.log','oasis-verify54h.log','oasis-verify54i.log',
 'home54.bmp','mode54-1.bmp','mode54-2.bmp','mode54-3.bmp','mode54-4.bmp',
 'mode54b-1.bmp','mode54b-2.bmp','mode54b-3.bmp','mode54b-4.bmp',
 'queue54.bmp','queue54-scroll.bmp','nphide54.bmp','npshow54.bmp','nphide54b.bmp','npshow54b.bmp',
 'seek54.bmp','seek54-drag.bmp','seek54b.bmp','seek54b-2.bmp','resume54.bmp',
 'menu54.bmp','menu54-closed.bmp','menu54b.bmp','menu54c.bmp',
 'settings54.bmp','settings54-scroll.bmp','settings54-scroll2.bmp','settings54-scroll3.bmp',
 'settings54-scroll4.bmp','settings54-scroll5.bmp',
 'fullscreen54.bmp','fs-exit54.bmp','mini54.bmp','restored54.bmp','now54.bmp','final54.bmp',
 'rec54.mp4','rec54.log')
foreach ($f in $files) {
  $p = Join-Path $home $f
  if (Test-Path $p) { Remove-Item $p -Force; Write-Output ("removed " + $f) }
}
if (Test-Path "$home\rec54") { Remove-Item "$home\rec54" -Recurse -Force; Write-Output "removed rec54 folder" }
if (Test-Path "$home\rec54.log") { Remove-Item "$home\rec54.log" -Force; Write-Output "removed rec54.log" }
Write-Output "--- leftover .ps1/.py/.bmp/.log in home (should be none of mine) ---"
Get-ChildItem $home -File | Where-Object { $_.Extension -in @('.ps1','.py','.bmp','.log') } | ForEach-Object { Write-Output ($_.Name) }
Write-Output "--- conhost/powershell/cmd SessionId 1 (sesudah) ---"
Get-CimInstance Win32_Process -Filter "SessionId=1" | Where-Object { $_.Name -in @('conhost.exe','powershell.exe','cmd.exe','pwsh.exe') } | ForEach-Object { Write-Output ($_.Name + " " + $_.ProcessId + " parent=" + $_.ParentProcessId) }
$p = Get-Process Oasis -ErrorAction SilentlyContinue
if ($p) { Write-Output ("OASIS-RUNNING id=" + $p.Id + " session=" + $p.SessionId + " start=" + $p.StartTime) } else { Write-Output "OASIS-NOT-RUNNING" }
Write-Output "CLEANUP-54-DONE"
