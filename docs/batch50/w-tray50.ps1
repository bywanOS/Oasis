$ErrorActionPreference = 'Continue'
$pyw = (Get-Command pythonw.exe -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source)
& $pyw C:\Users\Pongo\oasis-tray.py C:\Users\Pongo\flyout50.bmp C:\Users\Pongo\flyout50.txt
