$ErrorActionPreference = 'Continue'
$pyw = (Get-Command pythonw.exe -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source)
& $pyw C:\Users\Pongo\oasis-drag2.py 900 300 993 300 24 50 C:\Users\Pongo\npfix350.bmp
Start-Sleep -Seconds 1
& $pyw C:\Users\Pongo\oasis-hover.py 1150 700 C:\Users\Pongo\nphover250.bmp
Start-Sleep -Seconds 1
& $pyw C:\Users\Pongo\oasis-wheel.py 1150 700 -120 3 C:\Users\Pongo\npscroll350.bmp
Start-Sleep -Seconds 1
& $pyw C:\Users\Pongo\oasis-wheel.py 1150 700 120 3 C:\Users\Pongo\npscrollup350.bmp
