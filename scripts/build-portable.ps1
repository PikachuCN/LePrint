$ErrorActionPreference = "Stop"

$Root = Resolve-Path (Join-Path $PSScriptRoot "..")
$Dist = Join-Path $Root "dist"
$FrontendDist = Join-Path $Root "frontend-dist"
$ReleaseExe = Join-Path $Root "src-tauri\target\release\label-print-server.exe"
$PortableExe = Join-Path $Dist "label-print-server.exe"
$ShaFile = "$PortableExe.sha256"

Write-Host "开始构建便携式单文件 exe..." -ForegroundColor Cyan

if (Test-Path $Dist) {
  Write-Host "清理旧产物：$Dist"
  Remove-Item -LiteralPath $Dist -Recurse -Force
}

if (Test-Path $FrontendDist) {
  Write-Host "清理前端构建目录：$FrontendDist"
  Remove-Item -LiteralPath $FrontendDist -Recurse -Force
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

# 最终发布目录只保留便携 exe 和校验文件；前端静态资源由 Tauri 编译进 release exe。
Copy-Item -LiteralPath $ReleaseExe -Destination $PortableExe -Force

$hash = Get-FileHash -Path $PortableExe -Algorithm SHA256
"$($hash.Hash)  label-print-server.exe" | Set-Content -Path $ShaFile -Encoding UTF8

Write-Host "构建完成：" -ForegroundColor Green
Write-Host "  $PortableExe"
Write-Host "  $ShaFile"
