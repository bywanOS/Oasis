$ErrorActionPreference = 'Stop'
$dir = 'C:\Users\Pongo\Oasis'
$exp = @{
 'Oasis.exe' = '78FD12A35DF7F752CD2B91EE7D55FE168ADAAEB69443A734DDA597E9593FCE77'
 'oasis-updater.exe' = 'B4362C663FA3DD10EB0C3EEEF3F91168EA3934660B8B29125F837216EFCE6116'
 'WebView2Loader.dll' = '86545B66CDB0603BC26B626FB9AD610CB6E71F28D468F5EA66DF23B03DDA96D5'
}
foreach ($f in $exp.Keys) {
  $h = (Get-FileHash "C:\Users\Pongo\$f.new50" -Algorithm SHA256).Hash
  if ($h -ne $exp[$f]) { throw "staging hash mismatch $f $h" }
  Write-Output "staging ok $f"
}
$p = Get-Process Oasis -ErrorAction SilentlyContinue
if ($p) { Write-Output ("killing PID " + $p.Id); Stop-Process -Id $p.Id -Force }
Start-Sleep -Seconds 2
if (Get-Process Oasis -ErrorAction SilentlyContinue) { throw "Oasis masih jalan" }
foreach ($f in $exp.Keys) {
  $src = Join-Path $dir $f
  if (Test-Path $src) { Copy-Item $src "$src.bak-batch49-pre50" -Force }
}
foreach ($f in $exp.Keys) {
  Move-Item "C:\Users\Pongo\$f.new50" (Join-Path $dir $f) -Force
  $h = (Get-FileHash (Join-Path $dir $f) -Algorithm SHA256).Hash
  if ($h -ne $exp[$f]) { throw "installed hash mismatch $f $h" }
  Write-Output "installed ok $f"
}
$t = (Get-Date).AddMinutes(1).ToString('HH:mm')
schtasks /Delete /TN OasisLaunch50 /F 2>$null | Out-Null
schtasks /Create /TN OasisLaunch50 /TR "$dir\Oasis.exe" /SC ONCE /ST $t /IT /RL LIMITED /F
Write-Output "launch scheduled $t"
