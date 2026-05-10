$ErrorActionPreference = "Stop"

Write-Host "启动 Tauri 开发模式..." -ForegroundColor Cyan
pnpm tauri dev
