# Start QY MOVIE web server (if not running) and the Cloudflare Tunnel.
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $MyInvocation.MyCommand.Path
Set-Location $root

$token = (Get-Content "$root\.cloudflared-token" -Raw).Trim()
if (-not $token) { throw "缺少 .cloudflared-token" }

# 1. Web server on 127.0.0.1:8090
$listening = Get-NetTCPConnection -LocalPort 8090 -State Listen -ErrorAction SilentlyContinue
if (-not $listening) {
    Start-Process -FilePath "$root\qy-movie-server.exe" `
        -ArgumentList "--port","8090","--host","127.0.0.1","--token","qy-7Hk2p9x","--data-dir","$root\web-data" `
        -WorkingDirectory $root -WindowStyle Hidden
    Start-Sleep -Seconds 2
    Write-Host "Web server started: http://127.0.0.1:8090" -ForegroundColor Green
} else {
    Write-Host "Web server already listening on 8090" -ForegroundColor Yellow
}

# 2. Cloudflare Tunnel
Write-Host "Starting Cloudflare Tunnel..." -ForegroundColor Cyan
# --region us works around local DNS resolvers that refuse SRV queries.
& "$root\cloudflared.exe" --region us --edge-ip-version 4 tunnel run --token $token
