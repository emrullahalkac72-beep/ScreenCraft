$ErrorActionPreference = 'Stop'
$url = 'https://github.com/bblanchon/pdfium-binaries/releases/latest/download/pdfium-win-x64.tgz'
$root = Split-Path -Parent $PSScriptRoot
$archive = Join-Path $env:TEMP 'aptoza-pdfium-win-x64.tgz'
$extract = Join-Path $env:TEMP 'aptoza-pdfium-win-x64'
$target = Join-Path $root 'pdfium.dll'

Write-Host 'Resmi PDFium Windows x64 paketi indiriliyor...'
Invoke-WebRequest -Uri $url -OutFile $archive
if (Test-Path $extract) { Remove-Item $extract -Recurse -Force }
New-Item -ItemType Directory -Path $extract | Out-Null
 tar.exe -xzf $archive -C $extract
$dll = Get-ChildItem -Path $extract -Filter 'pdfium.dll' -Recurse | Select-Object -First 1
if (-not $dll) { throw 'Arşiv içinde pdfium.dll bulunamadı.' }
Copy-Item $dll.FullName $target -Force
# Derleme çıktısı klasörleri varsa DLL'i oraya da kopyala (cargo run/build için).
foreach ($profile in @('debug', 'release')) {
    $profileDir = Join-Path $root "target\$profile"
    if (Test-Path $profileDir) {
        Copy-Item $target (Join-Path $profileDir 'pdfium.dll') -Force
    }
}
Remove-Item $archive -Force
Remove-Item $extract -Recurse -Force
Write-Host "Tamamlandı: $target" -ForegroundColor Green
