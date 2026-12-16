$ErrorActionPreference = 'Continue'
$pyw = (Get-Command pythonw.exe -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source)
& $pyw C:\Users\Pongo\oasis-act.py drag 890 400 990 400 C:\Users\Pongo\nprest50.bmp
Start-Sleep -Seconds 2
& $pyw C:\Users\Pongo\oasis-act.py click 1255 69 C:\Users\Pongo\nphide50.bmp
