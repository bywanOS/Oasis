$ErrorActionPreference = 'Continue'
$pyw = (Get-Command pythonw.exe -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source)
& $pyw C:\Users\Pongo\oasis-act.py drag 900 400 993 400 C:\Users\Pongo\npfix50.bmp
Start-Sleep -Seconds 2
& $pyw C:\Users\Pongo\oasis-act.py click 1273 69 C:\Users\Pongo\nphide250.bmp
