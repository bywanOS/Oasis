$ErrorActionPreference = 'Stop'
$dir = 'C:\Users\Pongo\Oasis'
$exp = @{
 'Oasis.exe' = 'C2EBB9BB51EC6A5DFB1CCD2FF77163E9B51B431A0977F0B4DC86A6A4AB70D361'
 'oasis-updater.exe' = 'D97F751394103D8499CF44A42EFB7A4FED89B7088F048EF401F3078AA4B7D64A'
 'WebView2Loader.dll' = '86545B66CDB0603BC26B626FB9AD610CB6E71F28D468F5EA66DF23B03DDA96D5'
}
foreach ($f in $exp.Keys) {
  $h = (Get-FileHash "C:\Users\Pongo\$f.new48" -Algorithm SHA256).Hash
  if ($h -ne $exp[$f]) { throw "staging hash mismatch $f $h" }
  Write-Output "staging ok $f"
}
$p = Get-Process Oasis -ErrorAction SilentlyContinue
if ($p) { Write-Output ("killing PID " + $p.Id); Stop-Process -Id $p.Id -Force }
Start-Sleep -Seconds 2
if (Get-Process Oasis -ErrorAction SilentlyContinue) { throw "Oasis masih jalan" }
foreach ($f in $exp.Keys) {
  $src = Join-Path $dir $f
  if (Test-Path $src) { Copy-Item $src "$src.bak-batch47-pre48" -Force }
}
foreach ($f in $exp.Keys) {
  Move-Item "C:\Users\Pongo\$f.new48" (Join-Path $dir $f) -Force
  $h = (Get-FileHash (Join-Path $dir $f) -Algorithm SHA256).Hash
  if ($h -ne $exp[$f]) { throw "installed hash mismatch $f $h" }
  Write-Output "installed ok $f"
}
$t = (Get-Date).AddMinutes(1).ToString('HH:mm')
schtasks /Delete /TN OasisLaunch48 /F 2>$null | Out-Null
schtasks /Create /TN OasisLaunch48 /TR "$dir\Oasis.exe" /SC ONCE /ST $t /IT /RL LIMITED /F
Write-Output "launch scheduled $t"
