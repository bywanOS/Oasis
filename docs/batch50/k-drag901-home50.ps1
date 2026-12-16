$ErrorActionPreference = 'Continue'
$pyw = (Get-Command pythonw.exe -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source)
& $pyw C:\Users\Pongo\oasis-drag2.py 901 300 993 300 24 50 C:\Users\Pongo\npfix450.bmp
Start-Sleep -Seconds 1
& $pyw C:\Users\Pongo\oasis-act.py click 95 175 C:\Users\Pongo\hometop50.bmp
