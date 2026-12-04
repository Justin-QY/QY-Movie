$ErrorActionPreference = "Stop"

Write-Host "Building QY MOVIE (Tauri desktop + web server)..." -ForegroundColor Cyan
cargo build --release --bin qy-movie-server
cargo build --release --manifest-path src-tauri/Cargo.toml

if (!(Test-Path "dist")) {
    New-Item -ItemType Directory -Path "dist" | Out-Null
}

Copy-Item "target\release\qy-movie-server.exe" "qy-movie-server.exe" -Force
Copy-Item "target\release\qy-movie-tauri.exe" "qy-movie-tauri.exe" -Force
Copy-Item "target\release\WebView2Loader.dll" "WebView2Loader.dll" -Force
Copy-Item "assets\qy-movie.ico" "qy-movie.ico" -Force
Remove-Item "qy-movie.exe" -Force -ErrorAction SilentlyContinue
Remove-Item "dist\qy-movie.exe" -Force -ErrorAction SilentlyContinue

Copy-Item "README.md" "dist\README.md" -Force
Copy-Item "LICENSE" "dist\LICENSE" -Force
Copy-Item "web\HLS-LICENSE.txt" "dist\HLS-LICENSE.txt" -Force
Copy-Item "qy-movie-tauri.exe" "dist\qy-movie-tauri.exe" -Force
Copy-Item "WebView2Loader.dll" "dist\WebView2Loader.dll" -Force
Copy-Item "qy-movie-server.exe" "dist\qy-movie-server.exe" -Force
Copy-Item "qy-movie.ico" "dist\qy-movie.ico" -Force

if (Test-Path "docs") {
    if (Test-Path "dist\docs") { Remove-Item "dist\docs" -Recurse -Force }
    Copy-Item "docs" "dist\docs" -Recurse -Force
}

if (Test-Path "mpv\mpv.exe") {
    if (!(Test-Path "dist\mpv")) { New-Item -ItemType Directory -Path "dist\mpv" | Out-Null }
    Copy-Item "mpv\*" "dist\mpv\" -Recurse -Force
    Write-Host "Bundled mpv from .\mpv" -ForegroundColor Green
}

$version = "0.1.0"
$zip = "dist\qy-movie-$version-win64.zip"
if (Test-Path $zip) { Remove-Item $zip -Force }
$items = @(
    "qy-movie-tauri.exe",
    "WebView2Loader.dll",
    "qy-movie-server.exe",
    "qy-movie.ico",
    "README.md",
    "LICENSE",
    "dist\HLS-LICENSE.txt"
)
if (Test-Path "docs") { $items += "docs" }
if (Test-Path "dist\mpv") { $items += "dist\mpv" }
Compress-Archive -Path $items -DestinationPath $zip -Force

Write-Host "Desktop: qy-movie-tauri.exe (+ WebView2Loader.dll)" -ForegroundColor Green
Write-Host "Web:     qy-movie-server.exe" -ForegroundColor Green
Write-Host "Package: $zip" -ForegroundColor Green
