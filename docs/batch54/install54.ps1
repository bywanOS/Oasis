$ErrorActionPreference = 'Continue'
$dir = 'C:\Users\Pongo\Oasis'
$exp = @{
 'Oasis.exe' = 'F375A13A943A110F6EF10847FB45EC5508C7C917E0CC48D557CD9C7B0AB502E1'
 'oasis-updater.exe' = '9892ABA17D9461401EEC51C5F5050D5DDE77F182CFCA3ED860591A5E13D703E2'
 'WebView2Loader.dll' = '86545B66CDB0603BC26B626FB9AD610CB6E71F28D468F5EA66DF23B03DDA96D5'
}
foreach ($f in $exp.Keys) {
  $h = (Get-FileHash "C:\Users\Pongo\$f.new54" -Algorithm SHA256).Hash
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
  if (Test-Path $src) { Copy-Item $src "$src.bak-batch53-pre54" -Force; Write-Output ("backup ok " + $f) }
}
foreach ($f in $exp.Keys) {
  Move-Item "C:\Users\Pongo\$f.new54" (Join-Path $dir $f) -Force
  $h = (Get-FileHash (Join-Path $dir $f) -Algorithm SHA256).Hash
  if ($h -ne $exp[$f]) { throw "installed hash mismatch $f $h" }
  Write-Output "installed ok $f"
}
Write-Output "INSTALL-54-DONE"
