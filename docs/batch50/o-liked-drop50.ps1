$ErrorActionPreference = 'Continue'
$pyw = (Get-Command pythonw.exe -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source)
& $pyw C:\Users\Pongo\oasis-act.py click 95 355 C:\Users\Pongo\liked250.bmp
Start-Sleep -Seconds 2
& $pyw C:\Users\Pongo\oasis-act.py click 645 74 C:\Users\Pongo\drop250.bmp
