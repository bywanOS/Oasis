$ErrorActionPreference = 'Continue'
$p = Get-Process Oasis -ErrorAction SilentlyContinue
if ($p) {
  Write-Output ("RAM id=" + $p.Id + " WorkingSet=" + [math]::Round($p.WorkingSet64/1MB,1) + "MB Private=" + [math]::Round($p.PrivateMemorySize64/1MB,1) + "MB PeakWS=" + [math]::Round($p.PeakWorkingSet64/1MB,1) + "MB")
  Write-Output ("CPU=" + $p.CPU + " start=" + $p.StartTime)
} else { Write-Output "OASIS-NOT-RUNNING" }
$app = Join-Path $env:APPDATA "Oasis"
Write-Output ("APPDATA-Oasis exists: " + (Test-Path $app))
if (Test-Path $app) { Get-ChildItem $app | ForEach-Object { Write-Output ("  " + $_.Name + " " + $_.Length) } }
$sj = Join-Path $app "settings.json"
if (Test-Path $sj) { Get-Content $sj | Select-String -Pattern 'layout_now|layout_rail|np_hidden|detail_view|timeline_style|version|window' }
