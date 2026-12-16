$ErrorActionPreference = 'Continue'
$pyw = (Get-Command pythonw.exe -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source)
& $pyw C:\Users\Pongo\oasis-act.py click 500 776 C:\Users\Pongo\seekclick50.bmp
& $pyw C:\Users\Pongo\oasis-act.py click 255 20 C:\Users\Pongo\railhide50.bmp
Start-Sleep -Seconds 2
& $pyw C:\Users\Pongo\oasis-act.py click 255 20 C:\Users\Pongo\railshow50.bmp
