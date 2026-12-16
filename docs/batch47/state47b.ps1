$ErrorActionPreference = 'Continue'
$j = Get-Content "$env:APPDATA\Oasis\settings.json" -Raw | ConvertFrom-Json
Write-Output ("timeline_style=" + $j.timeline_style)
Write-Output ("detail_view=" + $j.detail_view)
$p = Get-Process Oasis -ErrorAction SilentlyContinue
if ($p) { Write-Output ("proc id=" + $p.Id + " session=" + $p.SessionId) } else { Write-Output "proc=none" }
