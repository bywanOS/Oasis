$ErrorActionPreference = 'Continue'
$pyw = (Get-Command pythonw.exe -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source)
& $pyw C:\Users\Pongo\oasis-act.py drag 993 400 893 400 C:\Users\Pongo\npwide50.bmp
Start-Sleep -Seconds 2
& $pyw C:\Users\Pongo\oasis-act.py drag 893 400 993 400 C:\Users\Pongo\npback50.bmp
