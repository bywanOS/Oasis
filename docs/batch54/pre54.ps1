$ErrorActionPreference = 'Continue'
$p = Get-Process Oasis -ErrorAction SilentlyContinue
if ($p) { Write-Output ("OASIS-RUNNING id=" + $p.Id + " session=" + $p.SessionId + " start=" + $p.StartTime) } else { Write-Output "OASIS-NOT-RUNNING" }
foreach ($f in @('Oasis.exe','oasis-updater.exe','WebView2Loader.dll')) {
  $path = "C:\Users\Pongo\Oasis\$f"
  if (Test-Path $path) { Write-Output ("INSTALLED " + $f + " " + (Get-FileHash $path -Algorithm SHA256).Hash) } else { Write-Output ("INSTALLED-MISSING " + $f) }
}
Write-Output "--- conhost/powershell/cmd SessionId 1 (sebelum) ---"
Get-CimInstance Win32_Process -Filter "SessionId=1" | Where-Object { $_.Name -in @('conhost.exe','powershell.exe','cmd.exe','pwsh.exe') } | ForEach-Object { Write-Output ($_.Name + " " + $_.ProcessId + " parent=" + $_.ParentProcessId + " cmd=" + $_.CommandLine) }
Write-Output "--- settings ---"
$sj = Join-Path $env:APPDATA "Oasis\settings.json"
if (Test-Path $sj) { Get-Content $sj | Select-String -Pattern 'layout_now|layout_rail|np_hidden|detail_view|timeline_style|window|version' } else { Write-Output "settings.json MISSING" }
Write-Output ("auth.bin exists: " + (Test-Path (Join-Path $env:APPDATA "Oasis\auth.bin")))
Write-Output ("Oasis dir: " + (Get-ChildItem "C:\Users\Pongo\Oasis" | ForEach-Object { $_.Name } | Out-String))
