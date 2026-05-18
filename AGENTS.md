# LePrint 开发规范

## 1. 项目目标

LePrint 是功能强大的 Web 打印组件，也是 Windows 优先的本地 Web 标签打印服务器，用于固定资产标签、快递单、HTML 动态标签、批量打印、模板编辑、打印调试、打印历史和第三方系统接入。核心链路必须是：

`Template/Data → HTML → WebView2 隐藏渲染 → Bitmap 位图 → 旋转/镜像/缩放/偏移 → Windows GDI / Chromium 打印`

最终主交付物必须是便携式单文件 Windows 可执行程序：`dist/label-print-server.exe`。

## 2. 语言规范

1. 所有新增代码注释必须使用中文。
2. 所有文档默认使用中文。
3. 脚本输出默认使用中文。
4. UI 用户可见文案默认使用中文。
5. API 字段名、函数名、类型名、变量名、第三方库名、Windows API 名称可以使用英文。
6. 错误码使用英文大写下划线，例如 `PRINTER_NOT_FOUND`。

## 3. 注释规范

1. 注释必须解释设计原因、边界条件、兼容性问题或风险点。
2. 不要写重复代码表面含义的注释。
3. 不允许写无意义注释，例如 `// TODO fix this`。
4. 推荐写法：`// TODO: 补充打印失败后的重试逻辑`。
5. 每次人工纠正项目规范后，必须判断是否需要更新本文档。

## 4. 技术栈规范

1. 前端必须使用 React、TypeScript、Vite、Arco Design React。
2. 桌面客户端必须使用 Tauri v2、Rust、WebView2、系统托盘、单实例。
3. 本地服务必须使用 Rust、Axum、Tokio、WebSocket、SQLite、Serde、tracing。
4. 打印链路必须使用 WebView2 渲染 HTML，位图处理后通过 Windows GDI / Winspool API 或 WebView2/Chromium 打印系统打印。
5. 禁止引入 Electron。

## 5. 目录规范

1. 前端源码放在 `src/`。
2. Tauri 和 Rust 后端放在 `src-tauri/`。
3. API、模板、打印、校准、Demo 和便携构建文档放在 `docs/`。
4. 第三方接入 Demo 放在 `demo/`，运行期也需要内置到本地服务。
5. 开发和构建脚本放在 `scripts/`。
6. 可以在子目录补充局部 `AGENTS.md` 细化规范。

## 6. Rust 代码规范

1. 使用 `Result` 表达失败，不要吞掉错误。
2. 日志使用 `tracing`，不得输出 Token、AI API Key、证书私钥或完整敏感业务数据。
3. Windows API 封装集中放在 `src-tauri/src/print/` 或对应系统模块内。
4. 打印能力通过 trait 抽象，真实打印和 mock 打印必须可替换。
5. `cargo fmt` 和 `cargo clippy` 应作为提交前检查。

## 7. TypeScript / React 代码规范

1. 所有页面文案使用中文。
2. 组件优先使用 Arco Design。
3. API 类型集中放在 `src/api/types.ts`。
4. API 调用集中放在 `src/api/client.ts` 或按领域拆分。
5. UI 状态必须清晰表达加载、失败、空数据和成功。

## 8. API 规范

1. API 基础路径为 `/api/v1`。
2. 认证使用 `Authorization: Bearer <token>`。
3. 统一错误响应：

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

4. 修改 API 后必须同步更新 `docs/api.md`。

## 9. 模板规范

1. 模板支持 `structured` 和 `html` 两种模式。
2. 两种模式最终必须进入同一渲染链路。
3. 结构化组件使用毫米坐标：`xMm`、`yMm`、`widthMm`、`heightMm`。
4. 毫米到像素换算公式：`px = mm / 25.4 * dpi`。
5. 修改模板结构后必须同步更新 `docs/template-schema.md`。

## 10. 渲染规范

1. 预览和最终打印必须复用同一套 HTML 生成逻辑。
2. 默认禁止加载外部网络资源。
3. HTML 模板必须经过安全处理。
4. 隐藏 WebView2 渲染必须等待 `window.__LABEL_READY__ === true`。
5. 渲染超时返回 `RENDER_TIMEOUT`，捕获失败返回 `WEBVIEW_CAPTURE_FAILED`。

## 11. 打印规范

1. 禁止把前端页面直接 `window.print()` 作为唯一最终打印实现；后端可以受控调用 WebView2/Chromium 打印 API。
2. 最终打印必须通过 Windows GDI / Winspool 或 WebView2/Chromium 打印系统。
3. 必须支持指定打印机、纸张、DPI、副本、批量任务、任务状态和取消。
4. 打印进度至少包含 `queued`、`rendering`、`spooling`、`printing`、`completed`、`failed`、`cancelled`。
5. 修改打印链路后必须同步更新 `docs/print-pipeline.md`。
6. 当前已验证可用的核心 GDI 打印路径不得随意重写：模板按自身尺寸渲染为最终 PNG，BitmapOps 完成旋转、镜像、缩放、偏移和贴纸张画布，然后由 Windows GDI 输出。
7. `rotation` 表示标签内容旋转，`options.paper` 表示旋转和校准后的最终纸张尺寸；例如 `40 x 80mm` 标签旋转 `90°` 后推荐纸张是 `80 x 40mm`。
8. GDI 打印必须按打印机 `LOGPIXELSX / LOGPIXELSY` 把毫米纸张换算成设备像素，禁止直接把模板位图像素当成打印机设备像素。
9. 当前正常打印依赖 `OpenPrinterW / DocumentPropertiesW / DEVMODE / CreateDCW / StartDocW / StartPage / StretchDIBits / EndPage / EndDoc` 这条路径；如果要改 `src-tauri/src/print/windows_gdi.rs`，必须先确认不会破坏已修复的白纸、纯黑、自定义纸张、旋转和第二次打印问题。
10. 打印任务必须在绘制失败时中止 GDI 文档，不能继续 `EndDoc` 伪装成功，避免打印机队列留下错误状态并影响第二次打印。
11. 调试校准页导出的最终 PNG 和真正送入打印机的最终位图必须保持同源；排查打印问题时优先对比软件目录 `Data/temp/` 中保存的打印前 PNG、GDI 自检页和真实打印结果。
12. 模板 `printSettings` 不只保存打印机、纸张和 DPI，也保存默认校准参数：`scaleX`、`scaleY`、`placement`、`offsetXmm`、`offsetYmm`。模板编辑器预览、测试打印、调试校准、批量打印和第三方只传 `templateId` 的打印请求都必须默认套用这些参数；只有请求显式传入对应 `options` 时才覆盖模板默认值。
13. 后续修改打印核心前至少执行 `cargo test --manifest-path src-tauri/Cargo.toml`、`powershell -ExecutionPolicy Bypass -File scripts\build-portable.ps1`，并手动验证“生成预览、导出最终 PNG、GDI 自检页、打印校准页、旋转 90° 标签打印”。

## 12. 单文件 exe 交付规范

1. 最高优先级交付物是 `dist/label-print-server.exe`。
2. 主程序必须包含 Tauri 主程序、本地 API 服务、前端 UI、默认模板、Demo 和 API 说明。
3. 不允许把 NSIS/MSI 安装包作为最终主交付物。
4. 不允许把运行所需前端静态文件散落在 exe 旁边。
5. 不依赖 sidecar 可执行文件作为主功能的一部分。
6. Releases 构建必须隐藏命令行窗口；调试模式才允许显示命令行窗口，便于查看开发日志。
7. 运行期配置、SQLite 数据库、日志、临时图片、证书等必须放在软件目录下的 `Data/` 目录，便于整体复制携带。
8. 修改构建方式后必须同步更新 `docs/portable-exe.md`。

## 13. WebView2 运行时检测规范

1. 在 Rust `main()` 或最早启动阶段检测 WebView2 Runtime。
2. 检测必须发生在创建 Tauri WebView 窗口之前。
3. 已安装则正常启动。
4. 未安装则提供 Evergreen Bootstrapper 自动安装引导。
5. 安装失败必须显示中文错误，并写入日志。
6. 第一版优先 Evergreen Bootstrapper，不默认分发 Fixed Runtime 目录。

## 14. 安全规范

1. 默认只监听 `127.0.0.1`。
2. 局域网访问必须手动开启。
3. 远程访问必须启用 Token。
4. Token、证书私钥、AI API Key 不允许写入日志。
5. 用户配置中的密钥只保存在本地。
6. 不提交任何密钥到 Git。
7. AI 只允许生成模板 JSON，不允许生成任意可执行脚本。

## 15. Git 提交规范

1. 必须使用 Git 管理项目。
2. 每完成一个独立功能提交一次。
3. 提交信息使用中文编写，并保留 Conventional Commits 的类型前缀，例如 `fix(print): 修复旋转标签打印白纸问题`、`feat(template): 支持 HTML 模板编辑`。
4. 不要把多个无关功能混在一个提交里。
5. 提交前尽量执行 `pnpm lint`、`pnpm typecheck`、`cargo fmt`、`cargo clippy`、`cargo test`。
6. 如果某项检查因本机环境损坏或组件缺失无法执行，必须在最终说明中写清具体原因，不要假装通过。

## 16. 测试规范

1. 逐步补充模板校验、变量合并、毫米换算、位图旋转、位图镜像测试。
2. API handler、任务状态流转、mock printer backend、WebView2 检测、便携路径生成都需要测试。
3. 无法访问真实打印机时必须使用 mock printer backend。

## 17. 文档规范

1. 所有文档使用中文。
2. API 字段名保留英文。
3. 每个 API 必须有请求示例和响应示例。
4. 每个错误码必须说明含义。
5. 修改接口、模板、打印链路或构建方式后同步更新对应文档。

## 18. Demo 规范

1. 源码仓库保留 `demo/index.html`。
2. 程序运行后通过本地服务内置访问 `/demo`。
3. Demo 必须能检查服务、读取打印机、预览、打印和订阅进度。
4. Demo 注释必须使用中文。

## 19. 禁止事项

1. 禁止引入 Electron。
2. 禁止把前端页面直接 `window.print()` 作为唯一最终打印实现。
3. 禁止默认监听公网或局域网地址。
4. 禁止把密钥、证书私钥或完整敏感业务数据写入日志。
5. 禁止把 NSIS/MSI 当作主交付物。

## 20. 当前开发优先级

1. 初始化仓库、中文规范、README、TASKS。
2. 建立 Tauri v2 + React + TypeScript + Arco Design 骨架。
3. 建立最小 Axum 健康检查服务。
4. 建立便携单 exe 构建脚本。
5. 为后续 WebView2、模板、打印和 Demo 内置保留清晰模块边界。
