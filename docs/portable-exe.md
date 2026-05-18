# 便携式单文件 exe 策略

项目最终主交付物必须是：

```text
dist/label-print-server.exe
```

该文件必须可以直接复制到 Windows 机器后双击运行，不要求用户先安装本软件。

## 构建策略

第一阶段构建脚本为：

```powershell
./scripts/build-portable.ps1
```

脚本职责：

1. 清理旧 `dist/` 产物。
2. 安装前端依赖。
3. 构建 Vite 前端资源。
4. 构建 Tauri release exe。
5. 使用 `pnpm tauri build --no-bundle` 避免把安装包作为主产物。
6. 复制 release exe 到 `dist/label-print-server.exe`。
7. 生成 SHA256 校验文件。

前端 Vite 构建输出目录为 `frontend-dist/`，Tauri 会把该目录的静态资源编译进 release exe。`dist/` 只保留最终便携 exe 和 SHA256 校验文件，避免重复构建时 Vite 清理目录误删或锁定 exe。

## GitHub Actions 自动构建

仓库提供 `.github/workflows/build-portable.yml`，用于在 GitHub Actions 中自动构建便携版 exe。该工作流复用本地构建脚本：

```powershell
.\scripts\build-portable.ps1
```

触发规则：

1. 推送到 `main` 或 `master` 分支时自动构建。
2. 向 `main` 或 `master` 发起 Pull Request 时自动构建。
3. 手动执行 `workflow_dispatch` 时自动构建。
4. 推送 `v*` 标签时自动构建，并把产物发布到 GitHub Release。

工作流产物：

```text
label-print-server.exe
label-print-server.exe.sha256
```

普通分支和 Pull Request 构建完成后，可在 Actions 页面下载 artifact。发布正式版本时，建议使用语义化标签，例如：

```powershell
git tag v0.1.0
git push origin v0.1.0
```

标签构建成功后，GitHub Release 会自动附带 `dist/label-print-server.exe` 和 `dist/label-print-server.exe.sha256`。CI 只负责自动构建和上传产物，真实打印机、WebView2 Runtime 安装引导和旋转标签打印仍需要在 Windows 实机上人工验收。

## 单文件资源原则

最终 exe 必须包含：

- Tauri 主程序
- Rust 本地 API 服务
- 前端 UI 静态资源
- 默认模板
- Demo 页面静态资源
- API 文档或内置接入说明
- WebView2 Runtime 检测逻辑
- WebView2 Runtime 自动安装引导逻辑

运行时不得要求用户手动复制模板、Demo、配置或前端资源到 exe 旁边。

当前初始化版本已经通过 Rust `include_str!` 将 `demo/index.html` 编译进本地服务，运行后可访问：

```text
http://127.0.0.1:17888/demo
```

## 运行期 Data 目录

运行期间必须把配置、数据库、日志、证书和临时位图写入 exe 同级的 `Data/` 目录，方便整体复制携带：

```text
label-print-server.exe
Data/
Data/config.json
Data/logs/
Data/data/label_print.db
Data/certs/
Data/temp/
```

不得默认写入 `%APPDATA%`、`%TEMP%` 或 `Program Files`。如果用户把 exe 复制到新目录，新的运行期配置和数据库也会跟随新目录下的 `Data/`。

当前初始化版本启动时会自动创建：

- `Data/logs/`
- `Data/data/`
- `Data/certs/`
- `Data/temp/`

如果 `Data/config.json` 不存在，程序会写入默认配置。默认配置只监听 `127.0.0.1`，局域网访问保持关闭。

## 命令行窗口

调试模式保留命令行窗口，方便开发时查看 `tracing` 输出。Release 构建使用 Windows GUI 子系统隐藏命令行窗口，日志写入 `Data/logs/`。

## URL Scheme

便携版不会依赖安装器写入 URL Scheme。用户可以在设置页主动注册或注销：

```text
labelprint://open
```

当前 Windows 实现写入：

```text
HKCU\Software\Classes\labelprint
HKCU\Software\Classes\labelprint\shell\open\command
```

启动命令格式为：

```text
"当前运行的 label-print-server.exe 路径" "%1"
```

该方式只影响当前用户，不需要管理员权限。复制 exe 到新目录后，如果希望 `labelprint://open` 指向新位置，需要重新在设置页点击“注册 URL Scheme”。

## WebView2 Runtime

Tauri 在 Windows 上需要 WebView2 Runtime。由于本项目主交付物不是安装包，不能依赖安装器安装 WebView2。

后续必须实现：

1. 在 Rust 启动最早阶段检测 WebView2 Runtime。
2. 检测必须发生在创建 Tauri WebView 窗口之前。
3. 已安装则正常启动。
4. 未安装则提供中文提示并启动 Evergreen Bootstrapper 安装。
5. 安装失败返回 `WEBVIEW2_INSTALL_FAILED` 并写入中文日志。

第一版优先 Evergreen Bootstrapper，不默认携带 Fixed Runtime 目录。

当前实现：

- 启动时先检查 WebView2 Runtime 注册表项和常见安装目录。
- 检测失败时会写入中文日志，并打开微软 Evergreen Bootstrapper 下载页。
- 当前版本尚未把 Bootstrapper 字节资源嵌入 exe，后续会升级为内置小安装器后再自动执行。

## 禁止事项

- 不把 NSIS/MSI 作为最终主交付物。
- 不把前端静态文件散落在 exe 旁边。
- 不依赖 sidecar 可执行文件承担主功能。
- 不默认分发完整 WebView2 Fixed Runtime 外部目录。
