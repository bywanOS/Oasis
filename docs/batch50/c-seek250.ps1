$ErrorActionPreference = 'Continue'
$pyw = (Get-Command pythonw.exe -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source)
& $pyw C:\Users\Pongo\oasis-shot.py C:\Users\Pongo\now50.bmp
& $pyw C:\Users\Pongo\oasis-act.py drag 400 776 850 776 C:\Users\Pongo\drag50.bmp
Start-Sleep -Seconds 3
& $pyw C:\Users\Pongo\oasis-shot.py C:\Users\Pongo\seek50b.bmp
