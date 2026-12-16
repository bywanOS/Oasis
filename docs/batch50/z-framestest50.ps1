$ErrorActionPreference = 'Continue'
$pyw = (Get-Command pythonw.exe -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source)
& $pyw C:\Users\Pongo\oasis-frames-test.py > C:\Users\Pongo\ftest50.txt 2>&1
Get-Content C:\Users\Pongo\ftest50.txt | Out-String
Get-ChildItem C:\Users\Pongo\ftest*.jpg | Select-Object Name,Length | Format-Table -AutoSize | Out-String
