$ErrorActionPreference = 'Continue'
$b = Get-Item 'C:\Users\Pongo\home47.bmp' -ErrorAction SilentlyContinue
if ($b) { Write-Output ("home47.bmp len=" + $b.Length) } else { Write-Output "home47.bmp MISSING" }
$t = Get-Content 'C:\Users\Pongo\state47.txt' -ErrorAction SilentlyContinue
if ($t) { Write-Output $t } else { Write-Output "state47.txt MISSING" }
$p = Get-Process Oasis -ErrorAction SilentlyContinue
if ($p) { Write-Output ("proc id=" + $p.Id + " session=" + $p.SessionId) } else { Write-Output "proc=none" }
Write-Output ("pyw=" + (Get-Command pythonw.exe -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source))
Write-Output ("py=" + (Get-Command py.exe -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source))
