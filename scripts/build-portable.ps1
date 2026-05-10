$ErrorActionPreference = "Stop"

$Root = Resolve-Path (Join-Path $PSScriptRoot "..")
$Dist = Join-Path $Root "dist"
$ReleaseExe = Join-Path $Root "src-tauri\target\release\label-print-server.exe"
$PortableExe = Join-Path $Dist "label-print-server.exe"
$ShaFile = "$PortableExe.sha256"

Write-Host "开始构建便携式单文件 exe..." -ForegroundColor Cyan

if (Test-Path $Dist) {
  Write-Host "清理旧产物：$Dist"
  Remove-Item -LiteralPath $Dist -Recurse -Force
}

New-Item -ItemType Directory -Force -Path $Dist | Out-Null

Write-Host "安装前端依赖..."
pnpm install

Write-Host "构建前端静态资源..."
pnpm build

Write-Host "构建 Tauri release exe（不生成安装包作为主产物）..."
pnpm tauri build --no-bundle

if (-not (Test-Path $ReleaseExe)) {
  throw "未找到 release exe：$ReleaseExe"
}

# Vite 构建也使用根目录 dist；最终发布目录必须只保留便携 exe 和校验文件。
Get-ChildItem -LiteralPath $Dist -Force | Remove-Item -Recurse -Force
Copy-Item -LiteralPath $ReleaseExe -Destination $PortableExe -Force

$hash = Get-FileHash -Path $PortableExe -Algorithm SHA256
"$($hash.Hash)  label-print-server.exe" | Set-Content -Path $ShaFile -Encoding UTF8

Write-Host "构建完成：" -ForegroundColor Green
Write-Host "  $PortableExe"
Write-Host "  $ShaFile"
