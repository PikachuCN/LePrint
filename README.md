# 标签打印服务

标签打印服务是一个 Windows 优先的本地 Web 打印标签服务器，面向固定资产标签、快递单、HTML 动态标签、批量打印、模板编辑、打印调试和第三方系统接入。

项目目标是交付一个可直接双击运行的便携式单文件程序：

```text
dist/label-print-server.exe
```

运行期配置、SQLite 数据库、日志、临时图片和证书会写入用户目录，例如 `%APPDATA%/LabelPrintServer/` 和 `%TEMP%/LabelPrintServer/`。

## 技术栈

- 前端：React、TypeScript、Vite、Arco Design React
- 桌面：Tauri v2、Rust、WebView2、系统托盘、单实例
- 本地服务：Axum、Tokio、WebSocket、SQLite、Serde、tracing
- 打印链路：HTML → WebView2 隐藏渲染 → Bitmap → 位图处理 → Windows GDI

## 当前阶段

当前仓库处于初始化阶段，已经规划并开始建立：

- 中文开发规范 `AGENTS.md`
- Tauri + React + Arco 基础桌面壳
- 最小本地健康检查 API：`GET /api/v1/health`
- 便携 exe 构建脚本
- Demo 和 API 文档初稿

真实打印机枚举、模板 CRUD、WebView2 位图捕获、GDI 打印和打印队列会按 `TASKS.md` 逐步实现。

## 开发命令

```powershell
pnpm install
pnpm dev
pnpm tauri dev
pnpm build
pnpm typecheck
pnpm lint
cargo test --manifest-path src-tauri/Cargo.toml
```

## 构建便携 exe

```powershell
./scripts/build-portable.ps1
```

脚本目标输出：

```text
dist/label-print-server.exe
dist/label-print-server.exe.sha256
```

## 本地 API

默认监听：

```text
http://127.0.0.1:17888/api/v1
```

健康检查：

```powershell
Invoke-RestMethod http://127.0.0.1:17888/api/v1/health
```

## 重要约束

- 最终主交付物必须是单文件 exe，不是 NSIS/MSI 安装包。
- 默认只监听 `127.0.0.1`。
- WebView2 Runtime 需要在创建 Tauri 窗口前检测。
- 禁止使用 Electron。
- 禁止将最终打印实现为浏览器 `print()`。
- 所有文档、注释、脚本输出和 UI 文案默认使用中文。
