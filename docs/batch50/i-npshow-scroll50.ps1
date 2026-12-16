$ErrorActionPreference = 'Continue'
$pyw = (Get-Command pythonw.exe -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source)
& $pyw C:\Users\Pongo\oasis-act.py click 1295 410 C:\Users\Pongo\npshow50.bmp
Start-Sleep -Seconds 1
& $pyw C:\Users\Pongo\oasis-act.py drag 898 300 993 300 C:\Users\Pongo\npfix250.bmp
Start-Sleep -Seconds 1
& $pyw C:\Users\Pongo\oasis-wheel.py 1150 400 -120 3 C:\Users\Pongo\npscroll50.bmp
Start-Sleep -Seconds 1
& $pyw C:\Users\Pongo\oasis-wheel.py 1150 400 120 3 C:\Users\Pongo\npscrollup50.bmp
