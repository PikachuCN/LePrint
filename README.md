# LePrint

中文 | [English](#leprint-1)

LePrint 是一个功能强大的 Web 打印组件，也是 Windows 优先的本地 Web 标签打印服务器，用于固定资产标签、快递单、HTML 动态标签、批量打印、模板编辑、打印调试、打印历史和第三方系统接入。

项目的核心目标是交付一个可以直接复制、双击运行的便携式单文件 Windows 程序：

```text
dist/label-print-server.exe
```

核心打印链路固定为：

```text
Template/Data -> HTML -> WebView2 隐藏渲染 -> Bitmap 位图 -> 旋转/镜像/缩放/偏移 -> Windows GDI / Chromium 打印
```

## 项目定位

- 本地优先：默认只监听 `127.0.0.1`，适合作为本机浏览器、ERP、WMS、资产系统或桌面客户端的标签打印网关。
- Windows 优先：桌面壳、打印能力、WebView2 Runtime 检测和 GDI 提交链路都面向 Windows 标签机环境设计。
- 单文件交付：主交付物是 `dist/label-print-server.exe`，不是 NSIS/MSI 安装包，也不依赖散落在 exe 旁边的前端静态文件。
- 模板驱动：支持结构化模板和 HTML 模板，两种模式最终进入同一套 HTML、位图和打印处理链路。
- 可调试：预览、最终 PNG 导出、GDI 自检页、打印历史、队列状态和 WebSocket 事件用于定位真实打印问题。

## 当前能力

- 桌面客户端：Tauri v2、系统托盘、单实例、WebView2 Runtime 启动前检测。
- 前端界面：React、TypeScript、Vite、Arco Design React，包含仪表盘、打印机、模板、批量打印、调试打印、打印历史和设置页面。
- 本地 API：Axum、Tokio、Serde、tracing，基础路径为 `http://127.0.0.1:17888/api/v1`。
- 模板系统：模板 CRUD、默认模板、模板导入导出、测试数据、结构化组件、变量合并、二维码和条码渲染。
- 渲染输出：模板预览、最终 PNG 导出、毫米到像素换算、旋转、镜像、缩放、偏移、九宫格贴放和调试网格。
- 打印链路：Windows 打印机枚举、打印机能力读取、GDI 位图打印、实验性 Chromium 位图打印、GDI 自检页、队列清理和打印任务状态。
- 任务和历史：打印任务队列、WebSocket 进度事件、取消任务、历史记录和重新打印。
- 第三方接入：内置 Demo、OpenAPI JSON、URL Scheme 注册接口和 JavaScript 客户端示例。

## 技术栈

| 层级 | 技术 |
| --- | --- |
| 前端 | React、TypeScript、Vite、Arco Design React |
| 桌面 | Tauri v2、Rust、WebView2、系统托盘、单实例 |
| 本地服务 | Axum、Tokio、WebSocket、SQLite、Serde、tracing |
| 渲染 | HTML Builder、WebView2、BitmapOps、PNG |
| 打印 | Windows GDI、Winspool API、WebView2/Chromium 打印 |
| 构建 | pnpm、Cargo、PowerShell、Tauri CLI |

## 目录结构

```text
.
|-- src/                 前端源码
|-- src-tauri/           Tauri 桌面壳和 Rust 后端
|-- docs/                API、模板、打印链路、校准、Demo 和便携构建文档
|-- demo/                第三方接入 Demo，运行期内置到本地服务
|-- scripts/             开发、检查和便携构建脚本
|-- dist/                便携 exe 输出目录
|-- frontend-dist/       Vite 构建输出，由 Tauri 编译进 exe
|-- AGENTS.md            项目开发规范
|-- TASKS.md             开发任务和里程碑
`-- README.md            项目说明
```

## 环境要求

- Windows 10 / Windows 11
- WebView2 Runtime
- Node.js 和 pnpm
- Rust toolchain
- Tauri v2 构建依赖
- 至少一台 Windows 可见打印机用于真实打印验证；没有真实打印机时应使用 mock 或仅验证预览、最终 PNG 和 API 流程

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

常用脚本：

```powershell
.\scripts\dev.ps1
.\scripts\check.ps1
.\scripts\build-portable.ps1
```

## 构建便携 exe

执行：

```powershell
.\scripts\build-portable.ps1
```

目标输出：

```text
dist/label-print-server.exe
dist/label-print-server.exe.sha256
```

构建脚本会安装前端依赖、构建 Vite 静态资源、执行 `pnpm tauri build --no-bundle`，然后把 release exe 复制为最终便携产物。`dist/` 只保留 exe 和 SHA256 校验文件。

## GitHub Actions 自动构建

仓库已内置 `.github/workflows/build-portable.yml`。推送到 `main` 或 `master`、向这些分支发起 Pull Request，或在 Actions 页面手动运行时，会在 Windows runner 上执行：

```powershell
.\scripts\build-portable.ps1
```

构建完成后可在 Actions artifact 中下载：

```text
label-print-server.exe
label-print-server.exe.sha256
```

推送 `v*` 标签会自动创建 GitHub Release 并上传同一组便携版产物。

## 本地 API

默认基础地址：

```text
http://127.0.0.1:17888/api/v1
```

健康检查：

```powershell
Invoke-RestMethod http://127.0.0.1:17888/api/v1/health
```

常用入口：

| 路径 | 说明 |
| --- | --- |
| `GET /api/v1/health` | 服务健康检查 |
| `GET /api/v1/service/info` | 服务能力和运行信息 |
| `GET /api/v1/openapi.json` | 内置 OpenAPI 3.1 文档 |
| `GET /api/v1/printers` | 读取 Windows 打印机列表 |
| `GET /api/v1/templates` | 读取模板列表 |
| `POST /api/v1/templates/preview` | 生成模板预览 |
| `POST /api/v1/templates/render/export` | 导出最终 PNG |
| `POST /api/v1/print/jobs` | 创建打印任务 |
| `GET /api/v1/print/history` | 读取打印历史 |
| `GET /api/v1/events` | WebSocket 任务事件 |
| `GET /demo` | 内置第三方接入 Demo |

启用 Token 后，受保护接口需要传入：

```http
Authorization: Bearer <token>
```

统一错误响应示例：

```json
{
  "ok": false,
  "error": {
    "code": "PRINTER_NOT_FOUND",
    "message": "未找到指定打印机",
    "details": {}
  }
}
```

## 运行期数据

程序运行时会把配置、数据库、日志、证书和临时位图写入软件目录下的 `Data/`，便于整体复制携带：

```text
Data/
Data/config.json
Data/logs/
Data/data/label_print.db
Data/certs/
Data/temp/
```

调试打印问题时，优先对比 `Data/temp/` 中保存的打印前 PNG、GDI 自检页和真实打印结果。

## 文档

- [API 文档](docs/api.md)
- [模板结构](docs/template-schema.md)
- [打印链路](docs/print-pipeline.md)
- [便携 exe](docs/portable-exe.md)
- [校准说明](docs/calibration.md)
- [Demo 接入](docs/demo-integration.md)
- [开发规范](AGENTS.md)
- [任务列表](TASKS.md)

## 关键约束

- 禁止引入 Electron。
- 禁止把前端页面直接 `window.print()` 作为唯一最终打印实现。
- 禁止默认监听公网或局域网地址。
- 禁止把 Token、AI API Key、证书私钥或完整敏感业务数据写入日志。
- 禁止把 NSIS/MSI 安装包作为最终主交付物。
- 修改 API、模板、打印链路或构建方式后，必须同步更新对应文档。

---

# LePrint

[中文](#leprint) | English

LePrint is a powerful Web printing component and a Windows-first local web label printing server for asset labels, shipping labels, dynamic HTML labels, batch printing, template editing, print debugging, print history, and third-party system integration.

The primary deliverable is a portable single-file Windows executable:

```text
dist/label-print-server.exe
```

The core print pipeline is:

```text
Template/Data -> HTML -> hidden WebView2 rendering -> Bitmap -> rotate/mirror/scale/offset -> Windows GDI / Chromium printing
```

## Positioning

- Local first: listens on `127.0.0.1` by default and works as a local print gateway for browsers, ERP, WMS, asset systems, or desktop clients.
- Windows first: the desktop shell, printer integration, WebView2 Runtime checks, and GDI submission path are designed for Windows label printer environments.
- Single-file delivery: the main artifact is `dist/label-print-server.exe`, not an NSIS/MSI installer, and frontend assets are embedded instead of being shipped next to the executable.
- Template driven: both structured templates and HTML templates flow into the same HTML, bitmap, and print processing pipeline.
- Debuggable: previews, final PNG export, GDI self-test pages, print history, queue status, and WebSocket events help diagnose real printer issues.

## Current Capabilities

- Desktop client: Tauri v2, tray icon, single instance, and early WebView2 Runtime detection.
- Frontend UI: React, TypeScript, Vite, and Arco Design React, with dashboard, printers, templates, batch print, debug print, print history, and settings pages.
- Local API: Axum, Tokio, Serde, and tracing under `http://127.0.0.1:17888/api/v1`.
- Template system: template CRUD, default templates, import/export, test data, structured components, variable merging, QR code rendering, and barcode rendering.
- Rendering output: template preview, final PNG export, millimeter-to-pixel conversion, rotation, mirroring, scaling, offsetting, placement, and debug grid.
- Print pipeline: Windows printer discovery, printer capabilities, GDI bitmap printing, experimental Chromium bitmap printing, GDI self-test, queue cleanup, and print job status.
- Jobs and history: print job queue, WebSocket progress events, cancellation, history records, and reprint support.
- Integration: embedded demo, OpenAPI JSON, URL Scheme registration APIs, and a JavaScript client example.

## Tech Stack

| Layer | Technologies |
| --- | --- |
| Frontend | React, TypeScript, Vite, Arco Design React |
| Desktop | Tauri v2, Rust, WebView2, tray icon, single instance |
| Local service | Axum, Tokio, WebSocket, SQLite, Serde, tracing |
| Rendering | HTML Builder, WebView2, BitmapOps, PNG |
| Printing | Windows GDI, Winspool API, WebView2/Chromium printing |
| Build | pnpm, Cargo, PowerShell, Tauri CLI |

## Repository Layout

```text
.
|-- src/                 Frontend source code
|-- src-tauri/           Tauri desktop shell and Rust backend
|-- docs/                API, template, print pipeline, calibration, demo, and portable build docs
|-- demo/                Third-party integration demo embedded into the local service
|-- scripts/             Development, check, and portable build scripts
|-- dist/                Portable executable output directory
|-- frontend-dist/       Vite build output embedded into the executable by Tauri
|-- AGENTS.md            Project development rules
|-- TASKS.md             Tasks and milestones
`-- README.md            Project overview
```

## Requirements

- Windows 10 / Windows 11
- WebView2 Runtime
- Node.js and pnpm
- Rust toolchain
- Tauri v2 build dependencies
- At least one Windows-visible printer for real print validation; without a real printer, use mock flows or verify previews, final PNG export, and API behavior only

## Development Commands

```powershell
pnpm install
pnpm dev
pnpm tauri dev
pnpm build
pnpm typecheck
pnpm lint
cargo test --manifest-path src-tauri/Cargo.toml
```

Common scripts:

```powershell
.\scripts\dev.ps1
.\scripts\check.ps1
.\scripts\build-portable.ps1
```

## Build Portable EXE

Run:

```powershell
.\scripts\build-portable.ps1
```

Expected output:

```text
dist/label-print-server.exe
dist/label-print-server.exe.sha256
```

The script installs frontend dependencies, builds the Vite frontend, runs `pnpm tauri build --no-bundle`, and copies the release executable to the portable output path. The `dist/` directory only keeps the executable and its SHA256 checksum.

## GitHub Actions Portable Build

The repository includes `.github/workflows/build-portable.yml`. Pushes to `main` or `master`, pull requests targeting those branches, and manual workflow runs build the portable executable on a Windows runner with:

```powershell
.\scripts\build-portable.ps1
```

The workflow uploads these artifacts:

```text
label-print-server.exe
label-print-server.exe.sha256
```

Pushing a `v*` tag automatically creates a GitHub Release and attaches the same portable files.

## Local API

Default base URL:

```text
http://127.0.0.1:17888/api/v1
```

Health check:

```powershell
Invoke-RestMethod http://127.0.0.1:17888/api/v1/health
```

Common endpoints:

| Path | Description |
| --- | --- |
| `GET /api/v1/health` | Service health check |
| `GET /api/v1/service/info` | Service capabilities and runtime information |
| `GET /api/v1/openapi.json` | Embedded OpenAPI 3.1 document |
| `GET /api/v1/printers` | List Windows printers |
| `GET /api/v1/templates` | List templates |
| `POST /api/v1/templates/preview` | Generate a template preview |
| `POST /api/v1/templates/render/export` | Export the final PNG |
| `POST /api/v1/print/jobs` | Create a print job |
| `GET /api/v1/print/history` | List print history |
| `GET /api/v1/events` | WebSocket job events |
| `GET /demo` | Embedded third-party integration demo |

When token authentication is enabled, protected endpoints require:

```http
Authorization: Bearer <token>
```

Unified error response example:

```json
{
  "ok": false,
  "error": {
    "code": "PRINTER_NOT_FOUND",
    "message": "未找到指定打印机",
    "details": {}
  }
}
```

## Runtime Data

The application writes configuration, database files, logs, certificates, and temporary bitmaps under the portable `Data/` directory next to the executable:

```text
Data/
Data/config.json
Data/logs/
Data/data/label_print.db
Data/certs/
Data/temp/
```

When diagnosing print issues, compare the pre-print PNG files, GDI self-test pages, and real printed output under `Data/temp/`.

## Documentation

- [API documentation](docs/api.md)
- [Template schema](docs/template-schema.md)
- [Print pipeline](docs/print-pipeline.md)
- [Portable EXE](docs/portable-exe.md)
- [Calibration](docs/calibration.md)
- [Demo integration](docs/demo-integration.md)
- [Development rules](AGENTS.md)
- [Task list](TASKS.md)

## Important Constraints

- Do not introduce Electron.
- Do not use frontend `window.print()` as the only final print implementation.
- Do not listen on public or LAN addresses by default.
- Do not write tokens, AI API keys, certificate private keys, or complete sensitive business data to logs.
- Do not treat NSIS/MSI installers as the primary deliverable.
- Keep the relevant documentation in sync whenever APIs, templates, the print pipeline, or the build flow change.
