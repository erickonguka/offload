param()

$buildTools  = "C:\Android\build-tools\35.0.0"
$unsigned    = "C:\laragon\www\offload\src-tauri\gen\android\app\build\outputs\apk\universal\release\app-universal-release-unsigned.apk"
$aligned     = "C:\laragon\www\offload\app-aligned.apk"
$signed      = "C:\laragon\www\offload\offload-release.apk"
$keystore    = "C:\laragon\www\offload\offload-release.keystore"
$alias       = "offload"
$storePass   = "offload123"
$keyPass     = "offload123"

if (-not (Test-Path $unsigned)) {
    Write-Error "Unsigned APK not found: $unsigned"
    exit 1
}

Write-Host "Aligning APK..." -ForegroundColor Cyan
if (Test-Path $aligned) { Remove-Item $aligned -Force }
& "$buildTools\zipalign.exe" -v -p 4 $unsigned $aligned
if ($LASTEXITCODE -ne 0) { Write-Error "zipalign failed"; exit 1 }

Write-Host "Signing APK..." -ForegroundColor Cyan
& "$buildTools\apksigner.bat" sign `
    --ks $keystore `
    --ks-key-alias $alias `
    --ks-pass "pass:$storePass" `
    --key-pass "pass:$keyPass" `
    --out $signed `
    $aligned
if ($LASTEXITCODE -ne 0) { Write-Error "apksigner failed"; exit 1 }

Remove-Item $aligned -ErrorAction SilentlyContinue

Write-Host ""
Write-Host "Signed APK ready:" -ForegroundColor Green
Write-Host "  $signed" -ForegroundColor White
Write-Host ""
