$ErrorActionPreference = 'Continue'
Write-Output (Get-Content 'C:\Users\Pongo\ram47.txt' -ErrorAction SilentlyContinue)
$p = Get-Process Oasis -ErrorAction SilentlyContinue
if ($p) { Write-Output ("proc id=" + $p.Id + " session=" + $p.SessionId) } else { Write-Output "proc=none" }
