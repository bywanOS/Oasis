$ErrorActionPreference = 'Continue'
$pyw = (Get-Command pythonw.exe -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source)
& $pyw C:\Users\Pongo\oasis-act.py click 645 74 C:\Users\Pongo\drop350.bmp
