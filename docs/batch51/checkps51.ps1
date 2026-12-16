$ErrorActionPreference = 'Continue'
foreach ($id in @(2180, 147080, 135252)) {
  $p = Get-Process -Id $id -ErrorAction SilentlyContinue
  if ($p) { Write-Output ("PID " + $id + " name=" + $p.ProcessName + " session=" + $p.SessionId + " start=" + $p.StartTime + " path=" + $p.Path) } else { Write-Output ("PID " + $id + " GONE") }
}
Write-Output "--- conhost/powershell/cmd SessionId 1 now ---"
Get-CimInstance Win32_Process -Filter "SessionId=1" | Where-Object { $_.Name -in @('conhost.exe','powershell.exe','cmd.exe','pwsh.exe') } | ForEach-Object { Write-Output ($_.Name + " " + $_.ProcessId + " parent=" + $_.ParentProcessId + " cmd=" + $_.CommandLine) }
