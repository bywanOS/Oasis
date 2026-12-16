$ErrorActionPreference = 'Continue'
$pyw = (Get-Command pythonw.exe -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source)
& $pyw C:\Users\Pongo\oasis-act.py click 95 75 C:\Users\Pongo\home250.bmp
Start-Sleep -Seconds 2
& $pyw C:\Users\Pongo\oasis-act.py drag 410 550 250 550 C:\Users\Pongo\dragcard50.bmp
