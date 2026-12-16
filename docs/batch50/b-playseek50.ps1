$ErrorActionPreference = 'Continue'
$pyw = (Get-Command pythonw.exe -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source)
& $pyw C:\Users\Pongo\oasis-act.py click 645 754 C:\Users\Pongo\play50.bmp
Start-Sleep -Seconds 4
& $pyw C:\Users\Pongo\oasis-act.py click 700 776 C:\Users\Pongo\seek50.bmp
