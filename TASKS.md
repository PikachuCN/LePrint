# 开发任务与里程碑

## 当前检查记录

- 2026-05-10：项目初始化中，首次检查将在依赖安装和基础文件写入后执行。
- 2026-05-10：`pnpm install`、`pnpm lint`、`pnpm typecheck`、`pnpm build`、`cargo fmt --manifest-path src-tauri/Cargo.toml --check`、`cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings` 已执行通过。
- 2026-05-10：`cargo test --manifest-path src-tauri/Cargo.toml` 在当前 Windows 环境被系统策略阻止运行新编译的未签名 exe，第三方 `webview2-com-sys` / `tauri-runtime` build script 启动时报“拒绝访问”。使用临时 `rustc` 探针也复现相同拒绝访问，因此记录为本机执行策略问题，非项目源码错误。
- 2026-05-10：修正本机 Cargo 目标目录执行权限后，`cargo test --manifest-path src-tauri/Cargo.toml` 已执行通过。当前仍保留上一条记录作为环境排查背景。
- 2026-05-10：新增 URL Scheme 状态查询、注册和注销能力；`pnpm lint`、`pnpm typecheck`、`pnpm build`、`cargo fmt --manifest-path src-tauri/Cargo.toml --check`、`cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`、`cargo test --manifest-path src-tauri/Cargo.toml` 均已执行通过。
- 2026-05-10：新增模板导入导出 API 和模板列表页操作；`pnpm lint`、`pnpm typecheck`、`pnpm build`、`cargo fmt --manifest-path src-tauri/Cargo.toml --check`、`cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`、`cargo test --manifest-path src-tauri/Cargo.toml` 均已执行通过。
- 2026-05-10：新增条形码组件 Schema、HTML SVG 生成和 GDI 预览绘制；`pnpm lint`、`pnpm typecheck`、`pnpm build`、`cargo fmt --manifest-path src-tauri/Cargo.toml --check`、`cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`、`cargo test --manifest-path src-tauri/Cargo.toml` 均已执行通过。
- 2026-05-10：新增文本自动缩放字体的 HTML 和 GDI 预览实现；`pnpm lint`、`pnpm typecheck`、`pnpm build`、`cargo fmt --manifest-path src-tauri/Cargo.toml --check`、`cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`、`cargo test --manifest-path src-tauri/Cargo.toml` 均已执行通过。
- 2026-05-10：新增最终渲染 PNG 导出 API 和调试页下载入口；`pnpm lint`、`pnpm typecheck`、`pnpm build`、`cargo fmt --manifest-path src-tauri/Cargo.toml --check`、`cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`、`cargo test --manifest-path src-tauri/Cargo.toml` 均已执行通过。
- 2026-05-10：新增内存打印任务队列和取消标记；`pnpm lint`、`pnpm typecheck`、`pnpm build`、`cargo fmt --manifest-path src-tauri/Cargo.toml --check`、`cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`、`cargo test --manifest-path src-tauri/Cargo.toml` 均已执行通过。
- 2026-05-10：新增历史打印重打 API 和历史页重打入口；`pnpm lint`、`pnpm typecheck`、`pnpm build`、`cargo fmt --manifest-path src-tauri/Cargo.toml --check`、`cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`、`cargo test --manifest-path src-tauri/Cargo.toml` 均已执行通过。
- 2026-05-10：新增打印机纸张校准参数 API 和调试页保存入口；`pnpm lint`、`pnpm typecheck`、`pnpm build`、`cargo fmt --manifest-path src-tauri/Cargo.toml --check`、`cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`、`cargo test --manifest-path src-tauri/Cargo.toml` 均已执行通过。
- 2026-05-10：新增内置 OpenAPI 3.1 JSON 描述端点 `/api/v1/openapi.json`，并同步 API 与 Demo 接入文档；`pnpm lint`、`pnpm typecheck`、`pnpm build`、`cargo fmt --manifest-path src-tauri/Cargo.toml --check`、`cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`、`cargo test --manifest-path src-tauri/Cargo.toml` 均已执行通过。
- 2026-05-10：新增打印任务渲染阶段全局限流，默认同一时间只允许一个标签进入 HTML/位图渲染；`pnpm lint`、`pnpm typecheck`、`pnpm build`、`cargo fmt --manifest-path src-tauri/Cargo.toml --check`、`cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`、`cargo test --manifest-path src-tauri/Cargo.toml` 均已执行通过。
- 2026-05-10：补齐 DebugPrint 调试画布，显示 1mm 网格、5mm 加粗网格、标签外框、可打印区域、组件边框和组件 ID；`pnpm lint`、`pnpm typecheck`、`pnpm build`、`cargo fmt --manifest-path src-tauri/Cargo.toml --check`、`cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`、`cargo test --manifest-path src-tauri/Cargo.toml` 均已执行通过。
- 2026-05-10：调试页“打印校准页”按钮接入真实打印任务 API，校准页复用内置模板和当前校准参数提交到队列；`pnpm lint`、`pnpm typecheck`、`pnpm build`、`cargo fmt --manifest-path src-tauri/Cargo.toml --check`、`cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`、`cargo test --manifest-path src-tauri/Cargo.toml` 均已执行通过。
- 2026-05-10：打印任务 `options.paper` 已传递到 Windows GDI，并在本次打印 DC 的 `DEVMODE` 中设置自定义纸张宽高；`pnpm lint`、`pnpm typecheck`、`pnpm build`、`cargo fmt --manifest-path src-tauri/Cargo.toml --check`、`cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`、`cargo test --manifest-path src-tauri/Cargo.toml` 均已执行通过。
- 2026-05-10：补全统一错误码枚举和 JSON 错误响应模型，并接入打印机、模板、预览和打印任务等主要接口；`pnpm lint`、`pnpm typecheck`、`pnpm build`、`cargo fmt --manifest-path src-tauri/Cargo.toml --check`、`cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`、`cargo test --manifest-path src-tauri/Cargo.toml` 均已执行通过。
- 2026-05-10：补齐基础模板编辑器，支持模板选择、组件列表、毫米网格画布、组件选中、属性面板、测试 JSON 和预览 PNG；`pnpm lint`、`pnpm typecheck`、`pnpm build`、`cargo fmt --manifest-path src-tauri/Cargo.toml --check`、`cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`、`cargo test --manifest-path src-tauri/Cargo.toml` 均已执行通过。
- 2026-05-10：模板编辑器支持组件拖动、1mm/5mm 磁力对齐和保存布局；`pnpm lint`、`pnpm typecheck`、`pnpm build`、`cargo fmt --manifest-path src-tauri/Cargo.toml --check`、`cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`、`cargo test --manifest-path src-tauri/Cargo.toml` 均已执行通过。
- 2026-05-10：模板编辑器新增测试打印入口，可用当前测试 JSON、模板尺寸和打印机名称创建打印任务；`pnpm lint`、`pnpm typecheck`、`pnpm build`、`cargo fmt --manifest-path src-tauri/Cargo.toml --check`、`cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`、`cargo test --manifest-path src-tauri/Cargo.toml` 均已执行通过。
- 2026-05-10：模板编辑器新增组件尺寸调整手柄和属性面板毫米精确输入；`pnpm lint`、`pnpm typecheck`、`pnpm build`、`cargo fmt --manifest-path src-tauri/Cargo.toml --check`、`cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`、`cargo test --manifest-path src-tauri/Cargo.toml` 均已执行通过。
- 2026-05-10：预览、导出最终 PNG 和打印任务渲染改为隐藏 WebView2 捕获链路，固定视口后等待 `window.__LABEL_READY__`，捕获 PNG 并转 RGBA 位图；`pnpm lint`、`pnpm typecheck`、`pnpm build`、`cargo fmt --manifest-path src-tauri/Cargo.toml --check`、`cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`、`cargo test --manifest-path src-tauri/Cargo.toml`、`scripts/build-portable.ps1` 均已执行通过，已生成 `dist/label-print-server.exe`。
- 2026-05-10：新增 OpenAI-compatible AI provider 本地配置、设置页入口和模板生成调用回退策略；`pnpm lint`、`pnpm typecheck`、`pnpm build`、`cargo fmt --manifest-path src-tauri/Cargo.toml --check`、`cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`、`cargo test --manifest-path src-tauri/Cargo.toml`、`scripts/build-portable.ps1` 均已执行通过，已生成 `dist/label-print-server.exe`。
- 2026-05-10：从 `dist/label-print-server.exe` 直接启动程序并完成自动验收：`/api/v1/health`、`/api/v1/service/info`、`/api/v1/printers`、`/api/v1/templates`、`/api/v1/ai/settings`、`/api/v1/openapi.json`、`/demo`、`/demo/js/label-print-client.js` 均返回正常；固定资产模板预览返回 `400x240` PNG dataUrl；已确认 `%APPDATA%/LabelPrintServer/` 下存在配置、日志和 SQLite 数据库。当前构建 SHA256：`99EC471FB7D8FE170D17AFEE59B1DA1278348D3E2D587DB7DC5BF77370300975`。
- 2026-05-10：模板编辑器补齐新增组件、文本/二维码/条形码/矩形属性编辑、复制粘贴、删除、锁定、层级调整和模板属性编辑；`pnpm lint`、`pnpm typecheck`、`pnpm build`、`cargo fmt --manifest-path src-tauri/Cargo.toml --check`、`cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`、`cargo test --manifest-path src-tauri/Cargo.toml`、`scripts/build-portable.ps1` 均已执行通过，已生成 `dist/label-print-server.exe`。
- 2026-05-14：补充 `table` 表格组件设计，明确默认值、校验规则、绑定规则、编辑器交互、API/OpenAPI 暴露策略和后续实现步骤；本阶段只做设计，不把 `table` 暴露为当前运行时可提交组件。已执行 `pnpm lint`、`pnpm typecheck`、`pnpm build`、`cargo fmt --manifest-path src-tauri/Cargo.toml --check`、`cargo test --manifest-path src-tauri/Cargo.toml --lib`、`scripts/build-portable.ps1`，已生成 `dist/label-print-server.exe`，SHA256：`B37E000C148A85E2D5FC6438A208681F58546A5203AEA0955A154B5D922143AC`。完整 `cargo test --manifest-path src-tauri/Cargo.toml` 的库测试 50 个通过，但本机 Windows 拒绝执行 bin 测试 exe；`cargo clippy` 因当前 Rust 工具链缺少 `clippy-driver.exe` 文件失败。

## Milestone 1：仓库与规范

- [x] 初始化 Git 仓库。
- [x] 创建 `AGENTS.md`。
- [x] 创建 `README.md`。
- [x] 创建 `TASKS.md`。
- [x] 写入中文开发规范。
- [x] 建立基础目录结构。
- [ ] 完成第一次提交。

提交：`chore: initialize repository and chinese agents guide`

## Milestone 2：Tauri + React + Arco 骨架

- [x] 初始化 Tauri v2。
- [x] 初始化 React + TypeScript + Vite。
- [x] 安装 Arco Design。
- [x] 创建基础页面。
- [x] 创建完整系统托盘菜单。
- [x] 创建单实例逻辑。
- [x] UI 文案中文。

提交：`feat(app): add tauri react arco application shell`

## Milestone 3：单文件 exe 构建基础

- [x] 创建 `scripts/build-portable.ps1`。
- [x] 以 `dist/label-print-server.exe` 为主输出目标。
- [x] 不把安装包作为主产物。
- [x] 创建 `docs/portable-exe.md`。
- [x] 设置页支持当前用户主动注册和注销 `labelprint://open`。

提交：`feat(build): add portable single exe build`

## Milestone 4：WebView2 Runtime 检测

- [x] 启动最早阶段检测 WebView2。
- [x] 缺失时提示并打开 Evergreen Bootstrapper 安装引导。
- [x] 安装失败给出中文错误。
- [x] 日志记录检测结果。

提交：`feat(runtime): detect and bootstrap webview2 runtime`

## Milestone 5：本地 API 服务

- [x] 使用 Axum 启动 HTTP API。
- [x] 默认监听 `127.0.0.1:17888`。
- [x] 添加 `/api/v1/health`。
- [x] 添加 `/api/v1/service/info`。
- [x] 添加基础 CORS。
- [x] 添加 Token 验证框架。
- [x] 添加 WebSocket 事件框架。

提交：`feat(api): add local service health endpoints`

## Milestone 6：配置、存储、日志

- [x] 便携模式路径管理。
- [x] 配置文件读写。
- [x] SQLite 初始化。
- [x] migrations。
- [x] tracing 日志。
- [x] 日志路径写入用户数据目录。

提交：`feat(storage): add portable config database and logging`

## Milestone 7：打印机能力

- [x] 枚举 Windows 打印机。
- [x] 获取默认打印机。
- [x] 获取驱动名、端口、状态。
- [x] 获取纸张列表。
- [x] 获取 DPI。
- [x] 获取可打印区域。
- [x] API 返回打印机能力。

提交：`feat(printer): list windows printers and capabilities`

## Milestone 8：模板 Schema 和 CRUD

- [x] 实现模板 Rust 结构体。
- [x] 实现 schema 校验。
- [x] 实现模板 CRUD API。
- [x] SQLite 存储模板。
- [x] 导入导出模板。
- [x] 内置固定资产模板。

提交：`feat(template): add template schema and crud api`

## Milestone 9：HTML 渲染与预览

- [x] 结构化模板转 HTML。
- [x] HTML 模板变量合并。
- [x] 二维码。
- [x] 条形码。
- [x] 自动缩放字体。
- [x] 文本样式、边框、底纹。
- [x] 预览 API 返回 PNG dataUrl。

提交：`feat(render): add html template preview renderer`

## Milestone 10：WebView2 位图捕获

- [x] 隐藏 WebView2 渲染。
- [x] 固定视口尺寸。
- [x] 等待资源加载完成。
- [x] 捕获 PNG。
- [x] 转 RGBA 位图。
- [x] 支持渲染超时。
- [x] 支持导出最终打印 PNG。

提交：`feat(render): capture bitmap from hidden webview2`

## Milestone 11：位图处理

- [x] rotate。
- [x] mirrorX。
- [x] mirrorY。
- [x] scaleX。
- [x] scaleY。
- [x] offsetXmm。
- [x] offsetYmm。
- [x] crop。
- [x] debug grid。

提交：`feat(bitmap): add print bitmap transformations`

## Milestone 12：Windows GDI 打印

- [x] 实现 Windows GDI 打印。
- [x] 支持指定打印机。
- [x] 支持副本数量。
- [x] 支持纸张大小。
- [x] 支持 Microsoft Print to PDF。
- [ ] 支持真实打印机。
- [x] 错误码完整。

提交：`feat(print): print rendered bitmap with windows gdi`

## Milestone 13：批量打印、进度、历史

- [x] 批量数据打印。
- [x] 打印任务队列。
- [x] 渲染限流。
- [x] WebSocket 推送进度。
- [x] 历史记录。
- [x] 重打。
- [x] 取消任务。

提交：`feat(print): add batch jobs progress and history`

## Milestone 14：模板编辑器

- [x] Arco 模板列表。
- [x] 模板编辑器。
- [x] 组件拖动。
- [x] 大小调整。
- [x] 磁力对齐。
- [x] 属性面板。
- [x] 测试数据。
- [x] 预览。
- [x] 测试打印。
- [x] 预览和测试打印支持打印机与纸张下拉选择。

提交：`feat(ui): add visual label template editor`

## Milestone 15：调试与校准

- [x] DebugPrint 页面。
- [x] 网格显示。
- [x] 可打印区域显示。
- [x] 校准页。
- [x] 打印机 + 纸张维度保存校准参数。
- [x] 导出预览 PNG 和最终打印 PNG。
- [x] 打印机与纸张标识改为驱动能力下拉选项。

提交：`feat(debug): add print calibration tools`

## Milestone 16：Demo 与文档

- [x] `docs/api.md` 完整。
- [x] `docs/demo-integration.md` 完整。
- [x] `demo/index.html` 完整。
- [x] 内置 `/demo` 路由。
- [x] JS SDK 示例。
- [x] OpenAPI JSON 或简化版接口描述。

提交：`docs: add api documentation and embedded demo`

## Milestone 17：AI 模板生成

- [x] AI 生成模板 API。
- [x] mock 生成器。
- [x] 可配置 OpenAI-compatible provider。
- [x] UI 生成入口。
- [x] schema 校验。
- [x] 生成后进入模板编辑器。

提交：`feat(ai): generate label templates from requirements`

## Milestone 18：最终便携 exe 验收

- [x] `dist/label-print-server.exe` 可独立运行。
- [x] 不依赖外部模板文件。
- [x] 不依赖外部 demo 文件。
- [x] 首次启动创建用户数据目录。
- [x] WebView2 缺失时有检测和安装引导。
- [x] API 服务正常。
- [x] UI 正常。
- [x] Demo 正常。
- [ ] 打印正常。

提交：`feat(release): produce portable single executable`
