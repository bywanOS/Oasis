$ErrorActionPreference = 'Continue'
$pyw = (Get-Command pythonw.exe -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source)
& $pyw -c "import PIL; print('PIL-OK', PIL.__version__)" 2> C:\Users\Pongo\pil50.txt | Out-Null
Get-Content C:\Users\Pongo\pil50.txt -ErrorAction SilentlyContinue | Out-String
$ff = 'C:\Users\Pongo\AppData\Local\Microsoft\WinGet\Links\ffmpeg.exe'
& $ff -y -f gdigrab -framerate 10 -i desktop -t 3 -c:v libx264 -pix_fmt yuv420p C:\Users\Pongo\recfull50.mp4 2> C:\Users\Pongo\recfull50.log | Out-Null
Write-Output ("ffmpeg-exit=" + $LASTEXITCODE)
Get-Item C:\Users\Pongo\recfull50.mp4 -ErrorAction SilentlyContinue | Select-Object Length | Format-List | Out-String
