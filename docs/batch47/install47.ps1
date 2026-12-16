$ErrorActionPreference = 'Stop'
$dir = 'C:\Users\Pongo\Oasis'
$exp = @{
 'Oasis.exe' = 'F25C09EFA9A3461F57059D3271CF5C18F7B77AD47DBB82A047A3B9FF4C9D597D'
 'oasis-updater.exe' = '47497FD58AFFFDF6E3DFBB70A1CD5E6AA931B2269ACC06C9F1A190FCA35E6042'
 'WebView2Loader.dll' = '86545B66CDB0603BC26B626FB9AD610CB6E71F28D468F5EA66DF23B03DDA96D5'
}
foreach ($f in $exp.Keys) {
  $h = (Get-FileHash "C:\Users\Pongo\$f.new47" -Algorithm SHA256).Hash
  if ($h -ne $exp[$f]) { throw "staging hash mismatch $f $h" }
  Write-Output "staging ok $f"
}
$p = Get-Process Oasis -ErrorAction SilentlyContinue
if ($p) { Write-Output ("killing PID " + $p.Id); Stop-Process -Id $p.Id -Force }
Start-Sleep -Seconds 2
if (Get-Process Oasis -ErrorAction SilentlyContinue) { throw "Oasis masih jalan" }
foreach ($f in $exp.Keys) {
  $src = Join-Path $dir $f
  if (Test-Path $src) { Copy-Item $src "$src.bak-batch46-pre47" -Force }
}
foreach ($f in $exp.Keys) {
  Move-Item "C:\Users\Pongo\$f.new47" (Join-Path $dir $f) -Force
  $h = (Get-FileHash (Join-Path $dir $f) -Algorithm SHA256).Hash
  if ($h -ne $exp[$f]) { throw "installed hash mismatch $f $h" }
  Write-Output "installed ok $f"
}
$t = (Get-Date).AddMinutes(1).ToString('HH:mm')
schtasks /Delete /TN OasisLaunch47 /F 2>$null | Out-Null
schtasks /Create /TN OasisLaunch47 /TR "$dir\Oasis.exe" /SC ONCE /ST $t /IT /RL LIMITED /F
Write-Output "launch scheduled $t"
