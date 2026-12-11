$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $MyInvocation.MyCommand.Path
Set-Location $root

Write-Host "Building QY for WEB (web server)..." -ForegroundColor Cyan
cargo build --release --manifest-path web\Cargo.toml

Write-Host "Building QY Movie desktop (Tauri)..." -ForegroundColor Cyan
cargo build --release --manifest-path desktop\src-tauri\Cargo.toml

if (!(Test-Path "dist")) {
    New-Item -ItemType Directory -Path "dist" | Out-Null
}

# Binaries next to build.ps1 for double-click use
Copy-Item "web\target\release\qy-movie-server.exe" "qy-movie-server.exe" -Force
Copy-Item "desktop\target\release\qy-movie-tauri.exe" "qy-movie-tauri.exe" -Force
Copy-Item "desktop\target\release\WebView2Loader.dll" "WebView2Loader.dll" -Force
Copy-Item "desktop\assets\qy-movie.ico" "qy-movie.ico" -Force

# dist/
Copy-Item "README.md" "dist\README.md" -Force
Copy-Item "LICENSE" "dist\LICENSE" -Force
Copy-Item "web\ui\HLS-LICENSE.txt" "dist\HLS-LICENSE.txt" -Force
Copy-Item "qy-movie-tauri.exe" "dist\qy-movie-tauri.exe" -Force
Copy-Item "WebView2Loader.dll" "dist\WebView2Loader.dll" -Force
Copy-Item "qy-movie-server.exe" "dist\qy-movie-server.exe" -Force
Copy-Item "qy-movie.ico" "dist\qy-movie.ico" -Force

$version = "2.0.0"
$zip = "dist\qy-movie-$version-win64.zip"
if (Test-Path $zip) { Remove-Item $zip -Force }
Compress-Archive -Path @(
    "qy-movie-tauri.exe",
    "WebView2Loader.dll",
    "qy-movie-server.exe",
    "qy-movie.ico",
    "README.md",
    "LICENSE",
    "dist\HLS-LICENSE.txt"
) -DestinationPath $zip -Force

Write-Host "Desktop: qy-movie-tauri.exe (+ WebView2Loader.dll)" -ForegroundColor Green
Write-Host "Web:     qy-movie-server.exe" -ForegroundColor Green
Write-Host "Package: $zip" -ForegroundColor Green
