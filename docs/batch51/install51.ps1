$ErrorActionPreference = 'Continue'
$dir = 'C:\Users\Pongo\Oasis'
$exp = @{
 'Oasis.exe' = '427B287639EF53DDEF16DF665765CED9CBED342B821AF8145C8BC3ABA010CD4E'
 'oasis-updater.exe' = 'C9FAFE23E0A7DB02B42BD4B426E7BE6141A20C7EB7E10B3191AA3CB995CE2E33'
 'WebView2Loader.dll' = '86545B66CDB0603BC26B626FB9AD610CB6E71F28D468F5EA66DF23B03DDA96D5'
}
foreach ($f in $exp.Keys) {
  $h = (Get-FileHash "C:\Users\Pongo\$f.new51" -Algorithm SHA256).Hash
  if ($h -ne $exp[$f]) { throw "staging hash mismatch $f $h" }
  Write-Output "staging ok $f"
}
$p = Get-Process Oasis -ErrorAction SilentlyContinue
if ($p) { Write-Output ("killing PID " + $p.Id); Stop-Process -Id $p.Id -Force }
Start-Sleep -Seconds 3
if (Get-Process Oasis -ErrorAction SilentlyContinue) { throw "Oasis masih jalan" }
Write-Output "Oasis stopped"
foreach ($f in $exp.Keys) {
  $src = Join-Path $dir $f
  if (Test-Path $src) { Copy-Item $src "$src.bak-batch50-pre51" -Force; Write-Output ("backup ok " + $f) }
}
foreach ($f in $exp.Keys) {
  Move-Item "C:\Users\Pongo\$f.new51" (Join-Path $dir $f) -Force
  $h = (Get-FileHash (Join-Path $dir $f) -Algorithm SHA256).Hash
  if ($h -ne $exp[$f]) { throw "installed hash mismatch $f $h" }
  Write-Output "installed ok $f"
}
Write-Output "INSTALL-51-DONE"
