$ErrorActionPreference = 'Continue'
$files = @('state47.ps1','hash47.ps1','install47.ps1','launch47.ps1','run47.ps1','check47.ps1','check47b.ps1','check47c.ps1','catram47.ps1','state47b.ps1','cleanup47.ps1','oasis-shot.py','oasis-act.py','oasis-ram.py','oasis-state.py','oasis-hover.py','oasis-2click.py','oasis-ram47.py','state47.txt','ram47.txt','home47.bmp','browse47.bmp','slidehover47.bmp','settings47.bmp','settings247.bmp','tldrop47.bmp','tldrop247.bmp','garis47.bmp','garis247.bmp','back2.bmp','back2b.bmp','play47.bmp','back47.bmp','fwd47.bmp','artist47.bmp','artist247.bmp','dl47.bmp','queue47.bmp','drag47.bmp')
foreach ($f in $files) {
  $p = "C:\Users\Pongo\$f"
  if (Test-Path $p) { Remove-Item $p -Force; Write-Output "removed $f" }
}
$p = Get-Process Oasis -ErrorAction SilentlyContinue
if ($p) { Write-Output ("proc id=" + $p.Id + " session=" + $p.SessionId) } else { Write-Output "proc=none" }
Write-Output ("exe_sha=" + (Get-FileHash 'C:\Users\Pongo\Oasis\Oasis.exe' -Algorithm SHA256).Hash)
Write-Output ("auth_sha=" + (Get-FileHash "$env:APPDATA\Oasis\auth.bin" -Algorithm SHA256).Hash)
Write-Output ("conhost=" + ((Get-Process conhost -ErrorAction SilentlyContinue | Where-Object { $_.SessionId -eq 1 } | Select-Object -ExpandProperty Id) -join ','))
schtasks /Delete /TN OasisLaunch47 /F 2>$null | Out-Null
schtasks /Delete /TN OasisRun47 /F 2>$null | Out-Null
Write-Output "tasks cleaned"
