param(
  [switch]$AutoInstall
)

$ErrorActionPreference = "Stop"

function Write-Step($Message) {
  Write-Host "==> $Message" -ForegroundColor Cyan
}

function Test-Command($Name) {
  $command = Get-Command $Name -ErrorAction SilentlyContinue
  return $null -ne $command
}

function Test-WebView2Runtime {
  $paths = @(
    "HKCU:\Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}",
    "HKLM:\Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}",
    "HKLM:\Software\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"
  )

  foreach ($path in $paths) {
    if (Test-Path $path) {
      return $true
    }
  }

  return $false
}

Write-Step "检查开发环境"

$checks = @(
  @{ Name = "Git"; Command = "git" },
  @{ Name = "Node.js"; Command = "node" },
  @{ Name = "pnpm"; Command = "pnpm" },
  @{ Name = "Rust Cargo"; Command = "cargo" },
  @{ Name = "Rustup"; Command = "rustup" }
)

foreach ($check in $checks) {
  if (Test-Command $check.Command) {
    Write-Host "[通过] $($check.Name)"
  } else {
    Write-Host "[缺失] $($check.Name)" -ForegroundColor Yellow
  }
}

if (Test-Command "cl") {
  Write-Host "[通过] MSVC 编译器"
} else {
  Write-Host "[提示] 未在当前终端发现 cl.exe。请确认已安装 MSVC Build Tools，并在开发者 PowerShell 中构建。" -ForegroundColor Yellow
}

$windowsSdkRoots = @(
  "${env:ProgramFiles(x86)}\Windows Kits\10",
  "${env:ProgramFiles(x86)}\Windows Kits\11"
)

if ($windowsSdkRoots | Where-Object { Test-Path $_ }) {
  Write-Host "[通过] Windows SDK"
} else {
  Write-Host "[缺失] Windows SDK" -ForegroundColor Yellow
}

if (Test-WebView2Runtime) {
  Write-Host "[通过] WebView2 Runtime"
} else {
  Write-Host "[缺失] WebView2 Runtime。运行期会提供 Evergreen Bootstrapper 安装引导。" -ForegroundColor Yellow
}

if ($AutoInstall) {
  Write-Step "自动安装轻量依赖"
  if (-not (Test-Command "pnpm")) {
    Write-Host "正在通过 Corepack 启用 pnpm..."
    corepack enable
    corepack prepare pnpm@10.33.0 --activate
  }

  Write-Host "大型工具链（MSVC Build Tools、Windows SDK、WebView2 Runtime）不会静默安装，请按中文提示手动确认安装。"
} else {
  Write-Host "默认仅检测环境。如需安装轻量依赖，请追加 -AutoInstall。"
}
