$ErrorActionPreference = "Stop"

Write-Host "Building QY MOVIE Tauri shell (release)..." -ForegroundColor Cyan
cargo build --release --manifest-path src-tauri/Cargo.toml

Copy-Item "target\release\qy-movie-tauri.exe" "qy-movie-tauri.exe" -Force
Copy-Item "target\release\WebView2Loader.dll" "WebView2Loader.dll" -Force

Write-Host "Output: qy-movie-tauri.exe" -ForegroundColor Green
Write-Host "Required: WebView2Loader.dll must stay next to the exe."
