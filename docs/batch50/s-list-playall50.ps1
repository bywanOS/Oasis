$ErrorActionPreference = 'Continue'
$pyw = (Get-Command pythonw.exe -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source)
& $pyw C:\Users\Pongo\oasis-act.py click 775 155 C:\Users\Pongo\list50.bmp
Start-Sleep -Seconds 2
& $pyw C:\Users\Pongo\oasis-act.py click 925 75 C:\Users\Pongo\playall50.bmp
