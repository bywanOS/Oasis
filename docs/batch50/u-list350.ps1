$ErrorActionPreference = 'Continue'
$pyw = (Get-Command pythonw.exe -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source)
& $pyw C:\Users\Pongo\oasis-hover.py 795 75 C:\Users\Pongo\hoverdrop250.bmp
Start-Sleep -Seconds 1
& $pyw C:\Users\Pongo\oasis-act.py click 795 75 C:\Users\Pongo\dropmenu250.bmp
Start-Sleep -Seconds 1
& $pyw C:\Users\Pongo\oasis-act.py click 775 157 C:\Users\Pongo\list350.bmp
