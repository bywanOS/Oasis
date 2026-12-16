$ErrorActionPreference = 'Continue'
$ff = 'C:\Users\Pongo\AppData\Local\Microsoft\WinGet\Links\ffmpeg.exe'
& $ff -y -f gdigrab -framerate 10 -offset_x -1671 -offset_y 146 -video_size 1312x801 -i desktop -t 5 -c:v libx264 -pix_fmt yuv420p C:\Users\Pongo\rectest50.mp4 2> C:\Users\Pongo\rectest50.log | Out-Null
Write-Output ("exit=" + $LASTEXITCODE)
Get-Item C:\Users\Pongo\rectest50.mp4 -ErrorAction SilentlyContinue | Select-Object Length | Format-List | Out-String
Get-Content C:\Users\Pongo\rectest50.log -Tail 5 | Out-String
