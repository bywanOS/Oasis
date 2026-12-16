$ErrorActionPreference = 'Continue'
$pyw = (Get-Command pythonw.exe -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source)
Write-Output ("pyw=" + $pyw)
& $pyw C:\Users\Pongo\oasis-shot.py C:\Users\Pongo\home48.bmp
Start-Sleep -Seconds 6
$b = Get-Item 'C:\Users\Pongo\home48.bmp' -ErrorAction SilentlyContinue
if ($b) { Write-Output ("home48.bmp len=" + $b.Length) } else { Write-Output "home48.bmp MISSING" }
