$ErrorActionPreference = 'Continue'
$dir = 'C:\Users\Pongo\Oasis'
$exp = @{
 'Oasis.exe' = 'C1532CA6A28196214EF0BBA08602D3BF8FC50D922B22E814119C0F1D32375EAC'
 'oasis-updater.exe' = '90279BDD02E258C2A56AB70305BA4019A82379D72869974CFB96A857119C6FF8'
 'WebView2Loader.dll' = '86545B66CDB0603BC26B626FB9AD610CB6E71F28D468F5EA66DF23B03DDA96D5'
}
foreach ($f in $exp.Keys) {
  $h = (Get-FileHash "C:\Users\Pongo\$f.new52" -Algorithm SHA256).Hash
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
  if (Test-Path $src) { Copy-Item $src "$src.bak-batch51-pre52" -Force; Write-Output ("backup ok " + $f) }
}
foreach ($f in $exp.Keys) {
  Move-Item "C:\Users\Pongo\$f.new52" (Join-Path $dir $f) -Force
  $h = (Get-FileHash (Join-Path $dir $f) -Algorithm SHA256).Hash
  if ($h -ne $exp[$f]) { throw "installed hash mismatch $f $h" }
  Write-Output "installed ok $f"
}
Write-Output "INSTALL-52-DONE"
