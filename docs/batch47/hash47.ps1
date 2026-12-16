foreach ($f in @('Oasis.exe','oasis-updater.exe','WebView2Loader.dll')) {
  $h = (Get-FileHash "C:\Users\Pongo\$f.new47" -Algorithm SHA256).Hash
  Write-Output "$f len=$($h.Length) $h"
}
