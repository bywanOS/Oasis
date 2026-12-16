$ErrorActionPreference = 'Continue'
$pyw = (Get-Command pythonw.exe -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source)
& $pyw C:\Users\Pongo\oasis-act.py click 795 75 C:\Users\Pongo\dropmenu50.bmp
Start-Sleep -Seconds 1
& $pyw C:\Users\Pongo\oasis-act.py click 775 157 C:\Users\Pongo\list250.bmp
