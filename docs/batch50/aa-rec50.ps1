$ErrorActionPreference = 'Continue'
$pyw = (Get-Command pythonw.exe -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source)
Remove-Item C:\Users\Pongo\rec50 -Recurse -Force -ErrorAction SilentlyContinue
& $pyw C:\Users\Pongo\oasis-rec50.py
Get-ChildItem C:\Users\Pongo\rec50 | Measure-Object | Select-Object -ExpandProperty Count
Get-Content C:\Users\Pongo\rec50.log | Out-String
