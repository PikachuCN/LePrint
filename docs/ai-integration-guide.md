# LePrint AI 集成指引

本文档用于指导第三方开发者和 AI 编程工具，把 LePrint 的模板列表、模板编辑器、打印机管理、预览、测试打印、批量打印、打印进度等能力重构进已有业务系统。

核心目标是：**目标系统用自己的 UI 框架重建界面，LePrint 继续作为本地打印内核和模板能力服务运行**。

不要把 LePrint 理解为一个必须复制 UI 源码的前端项目。LePrint 的稳定边界是本地服务、模板 JSON 结构、预览渲染、打印任务和 Windows 打印链路。

## 适用场景

当用户希望在现有系统中加入以下能力时，可以引用本文档交给 AI 执行：

- 在业务系统里管理 LePrint 标签模板。
- 在业务系统里重建模板列表和模板编辑器。
- 在业务系统里选择打印机、纸张、DPI 和校准参数。
- 在业务系统里预览标签 PNG。
- 在业务系统里发起测试打印、批量打印和重打。
- 在业务系统里显示打印任务进度、失败原因和历史记录。

目标系统可能使用任意技术栈，例如 Vue、React、Angular、Svelte、jQuery、原生 HTML、Ant Design、Element Plus、Naive UI、Material UI、内部组件库或低代码平台。AI 应优先适配目标系统现有架构，而不是强制引入 LePrint 当前前端依赖。

## 总原则

集成时遵守以下原则：

- 可以用目标系统自己的 UI 框架重建模板列表、模板编辑器、打印机管理、调试打印和打印历史。
- 不要求引入 React、Vite、Arco Design、Tauri 或 LePrint 当前前端页面代码。
- 必须保留 LePrint 模板 JSON Schema，详见 `docs/template-schema.md`。
- 必须保留 LePrint API 契约，详见 `docs/api.md` 或运行期 `GET /api/v1/openapi.json`。
- 所有预览必须调用 `POST /api/v1/templates/preview`，不要在目标系统里另写一套预览渲染逻辑作为最终依据。
- 所有最终打印必须调用 `POST /api/v1/print/jobs`，不要使用浏览器 `window.print()` 作为最终打印实现。
- 打印进度必须通过 `WS /api/v1/events` 或 `GET /api/v1/print/jobs/{jobId}` 获取。
- 模板尺寸、组件坐标、纸张、偏移和校准参数必须继续使用毫米单位。
- DPI 仅使用 LePrint 支持的值，当前为 `203`、`300`、`600`。
- `printSettings` 是模板默认打印设置，目标系统的编辑器必须能读取、保存并在打印时正确继承这些字段。

推荐架构是：

```text
目标系统 UI
  -> LePrint API Client
    -> http://127.0.0.1:17888/api/v1
      -> LePrint 本地服务
        -> Template/Data -> HTML -> WebView2 -> BitmapOps -> Windows GDI / Chromium 打印
```

## AI 必须先阅读的资料

AI 在动手集成前，必须先读取以下资料：

- `docs/api.md`：HTTP API、WebSocket 事件、错误响应和示例。
- `docs/template-schema.md`：模板结构、组件字段、毫米坐标、HTML 模板和 `printSettings`。
- `docs/print-pipeline.md`：打印链路、旋转、镜像、缩放、偏移、GDI 和调试要求。
- `docs/demo-integration.md`：第三方接入示例和 JS SDK 使用方式。
- `src/api/types.ts`：当前前端使用的 TypeScript 类型，可作为目标系统类型定义参考。
- `src/api/client.ts`：当前前端 API Client 的调用方式，可作为封装参考。

如果 LePrint 程序正在运行，还应优先读取机器可读接口：

```text
http://127.0.0.1:17888/api/v1/openapi.json
```

OpenAPI 描述覆盖运行时已经开放的接口。若 OpenAPI 与 Markdown 文档存在差异，集成时以当前运行的 OpenAPI 和实际接口响应为准，并保留兼容处理。

## 推荐集成架构

目标系统应新增一层 LePrint API Client，而不是让页面组件直接散落调用 `fetch`。

建议模块划分：

- `leprintClient`：封装 baseUrl、Token、请求、统一错误解析和服务未启动提示。
- `leprintTypes`：保存 `LabelTemplate`、`TemplatePreviewRequest`、`CreatePrintJobRequest` 等类型。
- `templateStore` 或等价状态模块：管理模板列表、当前模板、脏数据、测试数据和预览状态。
- `printerStore` 或等价状态模块：管理打印机列表、打印机能力、纸张、DPI 和默认选择。
- `printJobStore` 或等价状态模块：管理打印任务、WebSocket 事件、轮询兜底和错误展示。

默认服务地址：

```text
http://127.0.0.1:17888/api/v1
```

目标系统允许用户配置 baseUrl，但默认必须指向本机 `127.0.0.1`。如果无法连接 `GET /api/v1/health`，应提示用户启动 `label-print-server.exe`。如果用户已注册 URL Scheme，可以提供 `labelprint://open` 启动入口，但不要在网页中静默修改系统配置。

## 不要迁移的底层能力

以下能力必须继续由 LePrint 本地服务提供，不要复制或重写进目标系统：

- Tauri 桌面主程序。
- Windows WebView2 Runtime 检测和安装引导。
- 隐藏 WebView2 渲染和截图。
- HTML 安全处理和最终渲染链路。
- BitmapOps，包括旋转、镜像、缩放、偏移、裁剪和贴纸张画布。
- Windows GDI、Winspool、`OpenPrinterW`、`DEVMODE`、`CreateDCW`、`StartDocW`、`StretchDIBits` 等打印细节。
- Chromium / WebView2 打印兜底实现。
- 本地 SQLite 存储实现。
- 软件目录 `Data/` 的运行期数据布局。
- 打印队列 worker、任务状态流转和历史落库。

目标系统只负责：

- 编辑模板 JSON。
- 管理目标业务数据。
- 调用 LePrint API 预览和打印。
- 展示 LePrint 返回的状态、图片和错误信息。

## 可以重构进目标系统的功能

AI 可以把以下 UI 和交互重构进目标系统：

- 模板列表：读取、新建、改名、复制、删除、导入、导出。
- 模板编辑器：结构化组件画布、HTML 模板编辑、属性面板、图层顺序、锁定、显示隐藏、复制组件。
- 组件编辑：`text`、`qrcode`、`barcode`、`rect`。
- 测试数据编辑：支持 JSON 对象或对象数组。
- 模板 JSON 高级编辑：允许直接编辑完整模板 JSON，并做基础校验。
- 打印机管理：读取打印机、显示默认打印机、状态、驱动、端口。
- 打印机能力：读取纸张、DPI、可打印区域和自定义纸张支持情况。
- 打印机系统入口：打开打印首选项和打印机属性。
- 模板默认打印设置：打印机、纸张、DPI、旋转、镜像、缩放、贴放位置、毫米偏移。
- 预览 PNG：调用 LePrint 预览接口并显示 `dataUrl`。
- 导出最终 PNG：调用渲染导出接口用于调试。
- 测试打印：使用模板测试数据提交打印任务。
- 批量打印：把业务数据数组提交给打印接口。
- 打印历史：分页读取、删除、清空和基于历史重打。
- 打印进度：订阅 WebSocket 或查询任务接口。
- AI 模板生成设置和生成入口：可选接入 `/ai/settings` 和 `/ai/templates/generate`。

重构这些功能时，UI 风格应完全服从目标系统。不要照搬 LePrint 的页面布局、Arco 组件或 CSS，除非目标系统明确希望保持一致。

## API Client 封装要求

目标系统应至少封装以下方法：

```ts
type LePrintClientOptions = {
  baseUrl?: string;
  token?: string;
};
```

建议 API Client 覆盖：

- `health()` -> `GET /health`
- `getServiceInfo()` -> `GET /service/info`
- `getUrlSchemeStatus()` -> `GET /service/url-scheme`
- `getPrinters()` -> `GET /printers`
- `getPrinterCapabilities(printerName)` -> `GET /printers/{printerName}/capabilities`
- `openPrinterPreferences(printerName)` -> `POST /printers/{printerName}/preferences/open`
- `openPrinterProperties(printerName)` -> `POST /printers/{printerName}/properties/open`
- `clearPrinterQueue(printerName)` -> `POST /printers/{printerName}/queue/clear`
- `getTemplates()` -> `GET /templates`
- `getTemplate(templateId)` -> `GET /templates/{templateId}`
- `createTemplate(template)` -> `POST /templates`
- `saveTemplate(template)` -> `PUT /templates/{templateId}`
- `deleteTemplate(templateId)` -> `DELETE /templates/{templateId}`
- `exportTemplates()` -> `GET /templates/export`
- `exportTemplate(templateId)` -> `GET /templates/{templateId}/export`
- `importTemplates(templates, overwrite)` -> `POST /templates/import`
- `previewTemplate(request)` -> `POST /templates/preview`
- `exportRenderedPng(request)` -> `POST /templates/render/export`
- `createPrintJob(request)` -> `POST /print/jobs`
- `getPrintJob(jobId)` -> `GET /print/jobs/{jobId}`
- `cancelPrintJob(jobId)` -> `DELETE /print/jobs/{jobId}`
- `getPrintHistory(page, pageSize)` -> `GET /print/history`
- `reprintHistory(historyId)` -> `POST /print/history/{historyId}/reprint`
- `deletePrintHistory(historyId)` -> `DELETE /print/history/{historyId}`
- `clearPrintHistory()` -> `DELETE /print/history`
- `getCalibration(printerName, paperKey, dpi)` -> `GET /calibrations`
- `saveCalibration(calibration)` -> `PUT /calibrations`
- `connectEvents()` -> `WS /events`

统一错误处理要求：

- 如果接口返回统一错误响应，优先展示 `error.message`，并保留 `error.code` 便于排查。
- 如果服务未启动、连接失败或 CORS 被阻止，提示用户启动 LePrint 本地服务并检查地址。
- 不要把 Token、证书私钥、AI API Key 或完整敏感业务数据写入日志。
- 对 `DELETE`、清空队列、清空历史等破坏性操作必须二次确认。

请求头要求：

```http
Authorization: Bearer <token>
```

当 LePrint 本地配置未启用 Token 时，可以不传认证头。目标系统应支持未来启用 Token 的情况。

## 模板列表迁移要求

模板列表页面至少应支持：

- 加载模板列表：`GET /templates`。
- 空状态：没有模板时显示清晰提示。
- 失败状态：读取失败时显示错误并提供重试。
- 新建模板：构造合法 `LabelTemplate` 后调用 `POST /templates`。
- 改名：修改 `name` 和 `updatedAt` 后调用 `PUT /templates/{templateId}`。
- 复制：深拷贝模板、生成新 `id`、更新名称和时间后调用 `POST /templates`。
- 删除：二次确认后调用 `DELETE /templates/{templateId}`。
- 导入：支持模板对象、模板数组或模板包，最终调用 `POST /templates/import`。
- 导出单个模板：`GET /templates/{templateId}/export`。
- 导出全部模板：`GET /templates/export`。

模板列表建议显示：

- 模板名称。
- 模板 ID。
- 模式：`structured` 或 `html`。
- 尺寸：`size.widthMm x size.heightMm`。
- DPI：`size.dpi`。
- 组件数量。
- 默认打印机和纸张，来自 `printSettings`。
- 更新时间。

新建模板默认值建议：

```json
{
  "mode": "structured",
  "version": 1,
  "size": {
    "widthMm": 50,
    "heightMm": 30,
    "dpi": 203
  },
  "layout": {
    "rotation": 0,
    "mirrorX": false,
    "mirrorY": false
  },
  "params": [],
  "components": [],
  "testData": [
    {
      "assetCode": "FA-2026-0001",
      "assetName": "ThinkPad X1",
      "department": "IT 部门"
    }
  ]
}
```

HTML 模板默认值建议包含 `html.content` 和 `html.css`，并提供一条匹配变量的 `testData`。

## 模板编辑器迁移要求

模板编辑器是目标系统中最复杂的部分。AI 应用目标系统自己的组件库重建它，但必须遵守 LePrint 模板结构。

编辑器建议包含：

- 顶部或侧边模板选择器。
- 画布区域：按模板物理尺寸等比例显示。
- 组件工具栏：文本、二维码、条形码、矩形。
- 图层或组件列表：显示组件顺序、类型、绑定和锁定状态。
- 属性面板：编辑模板、组件和打印设置。
- 测试数据编辑区。
- 预览按钮。
- 保存按钮。
- 测试打印按钮。
- JSON 高级编辑入口。

画布要求：

- 画布使用模板 `size.widthMm` 和 `size.heightMm` 计算比例。
- 组件使用 `xMm`、`yMm`、`widthMm`、`heightMm` 绝对定位。
- 拖拽、缩放和键盘微调最终都必须写回毫米值。
- 建议以 `0.5mm` 或 `1mm` 为吸附步进。
- 组件不能拖出标签边界，最小尺寸建议不小于 `2mm`。
- 画布只是编辑辅助，不是最终打印依据；最终预览仍以 LePrint 预览接口返回的 PNG 为准。

组件支持要求：

- `text`：支持固定 `text`、`binding`、字体、字号、粗体、斜体、反白、自动缩小、对齐、垂直对齐、颜色、背景和边框。
- `qrcode`：支持固定 `value`、`binding`、纠错等级、背景和边框。
- `barcode`：支持固定 `value`、`binding`、格式、是否显示文本、背景和边框。
- `rect`：支持外框、颜色和尺寸。

组件字段应保持原样存入 `components` 数组。目标系统可以为 UI 增加临时状态，但保存前不能破坏 LePrint Schema。

HTML 模板编辑要求：

- `mode: "html"` 时编辑 `html.content` 和 `html.css`。
- HTML 和 CSS 可以使用 `{{field}}` 或 `{{receiver.name}}` 变量插值。
- 不要允许用户依赖外部网络资源作为稳定打印内容。
- 不要在目标系统里执行用户 HTML 中的脚本。
- 保存前必须保证 `html.content` 非空。

测试数据要求：

- 编辑器应允许输入 JSON 对象或对象数组。
- 单个对象用于预览时可自动包装为数组保存。
- 预览使用第一条数据。
- 测试打印使用全部数据。
- JSON 语法错误时允许用户继续编辑草稿，但不要把非法 `testData` 保存到模板。

保存要求：

- 保存模板必须调用 `PUT /templates/{templateId}`。
- 保存前更新 `updatedAt`。
- 如果服务端返回 `INVALID_TEMPLATE`，必须把中文错误展示给用户。
- 不要只在前端校验后本地保存，最终必须经过 LePrint 服务端校验。

## 打印机管理迁移要求

打印机管理页面至少应支持：

- 读取打印机列表：`GET /printers`。
- 显示名称、默认打印机标记、驱动、端口和状态。
- 刷新列表。
- 打开打印首选项：`POST /printers/{printerName}/preferences/open`。
- 打开打印机属性：`POST /printers/{printerName}/properties/open`。
- 读取打印机能力：`GET /printers/{printerName}/capabilities`。
- 清空打印队列：`POST /printers/{printerName}/queue/clear`，必须二次确认。

打印机状态建议中文显示：

| 状态 | 建议文案 |
| --- | --- |
| `ready` | 就绪 |
| `paused` | 暂停 |
| `printing` | 打印中 |
| `offline` | 离线 |
| `error` | 错误 |
| `unknown` | 未知 |

模板编辑器中的打印设置应从打印机能力中生成纸张和 DPI 选项。若读取能力失败，应允许使用模板尺寸作为兜底纸张，但要提示用户。

## 预览、测试打印和批量打印

预览流程：

1. 从当前编辑器状态构造模板草稿。
2. 从测试数据中取第一条对象。
3. 调用 `POST /templates/preview`。
4. 把返回的 `dataUrl` 显示为 PNG 图片。

预览请求必须包含：

- `templateId`
- `template`，用于未保存草稿预览
- `data`
- `options.paper`
- `options.rotation`
- `options.mirrorX`
- `options.mirrorY`
- `options.scaleX`
- `options.scaleY`
- `options.placement`
- `options.offsetXmm`

测试打印流程：

1. 确认已选择打印机，或模板 `printSettings.printerName` 存在。
2. 如果模板有未保存改动，先保存模板。
3. 解析测试数据为对象数组。
4. 调用 `POST /print/jobs`。
5. 展示返回的 `jobId`、`status` 和总条数。
6. 订阅 WebSocket 或轮询任务状态。

批量打印流程：

1. 从业务系统读取多条业务数据。
2. 把业务数据映射为模板变量对象数组。
3. 调用 `POST /print/jobs`，其中 `data` 必须是数组。
4. `copies` 表示每条数据打印几份。
5. 最终标签数量为 `data.length * copies`。

请求示例：

```json
{
  "printerName": "Xprinter XP-D35E",
  "templateId": "asset-50x30",
  "copies": 1,
  "data": [
    {
      "assetCode": "FA-2026-0001",
      "assetName": "ThinkPad X1",
      "department": "IT 部门"
    }
  ],
  "options": {
    "paper": {
      "widthMm": 50,
      "heightMm": 30
    },
    "dpi": 203,
    "rotation": 0,
    "mirrorX": false,
    "mirrorY": false,
    "scaleX": 1,
    "scaleY": 1,
    "placement": "center",
    "offsetXmm": 0,
    "offsetYmm": 0
  }
}
```

如果打印请求省略某些 `options` 字段，LePrint 会尝试使用模板 `printSettings` 中的默认值。目标系统的 UI 仍应尽量让用户看见当前实际使用的打印机、纸张、DPI 和校准参数。

## 打印进度和错误处理

打印任务状态包括：

- `queued`
- `rendering`
- `spooling`
- `printing`
- `completed`
- `failed`
- `cancelled`

WebSocket 地址：

```text
ws://127.0.0.1:17888/api/v1/events
```

事件示例：

```json
{
  "type": "print.job.updated",
  "jobId": "job_1788888888888",
  "status": "printing",
  "progress": {
    "rendered": 1,
    "printed": 0,
    "total": 2
  }
}
```

目标系统应实现：

- WebSocket 自动重连。
- 对当前页面关注的 `jobId` 过滤事件。
- WebSocket 不可用时，用 `GET /print/jobs/{jobId}` 轮询兜底。
- `failed` 时展示 `message` 和错误码。
- `completed` 时提示打印完成。
- `cancelled` 时提示任务已取消。

常见错误码应直接展示中文说明，并保留英文错误码：

- `SERVICE_NOT_READY`
- `UNAUTHORIZED`
- `FORBIDDEN_ORIGIN`
- `INVALID_TEMPLATE`
- `INVALID_DATA`
- `TEMPLATE_NOT_FOUND`
- `PRINTER_NOT_FOUND`
- `PRINTER_OFFLINE`
- `PAPER_NOT_SUPPORTED`
- `RENDER_TIMEOUT`
- `WEBVIEW_CAPTURE_FAILED`
- `BITMAP_PROCESS_FAILED`
- `GDI_DRAW_FAILED`
- `JOB_CANCELLED`
- `INTERNAL_ERROR`

## 给 AI 的固定提示词

用户可以把下面这段提示词交给其他 AI 编程工具，并附上本文档的 GitHub 链接：

```text
你正在把 LePrint 的模板编辑器、模板列表、打印机管理、预览和打印能力集成到一个已有系统中。

请先阅读 LePrint 仓库中的 docs/ai-integration-guide.md、docs/api.md、docs/template-schema.md、docs/print-pipeline.md 和 docs/demo-integration.md。

你的任务不是复制 LePrint 的 React/Arco 页面，也不是把 Tauri、Rust、WebView2、GDI 或 Winspool 打印链路迁移进目标系统。你的任务是用目标系统现有 UI 框架和代码风格，重建 LePrint 的模板管理和打印操作界面。

必须保留：
1. LePrint 模板 JSON Schema。
2. /api/v1/templates 系列接口。
3. /api/v1/templates/preview 预览接口。
4. /api/v1/print/jobs 打印接口。
5. /api/v1/events 打印进度事件。
6. 毫米单位、DPI 和组件坐标规则。
7. printSettings 默认打印机、纸张、DPI、缩放、贴放位置和偏移语义。
8. 统一错误响应和错误码展示。

请先识别目标系统使用的框架、路由、状态管理、请求封装、组件库和权限模型，然后按目标系统风格实现：
- LePrint API Client
- 模板列表
- 模板编辑器
- HTML 模板编辑
- 测试数据编辑
- 打印机管理
- 预览 PNG
- 测试打印
- 批量打印
- 打印历史
- 打印进度订阅

禁止：
- 不要强制引入 Arco Design。
- 不要引入 Electron。
- 不要使用 window.print() 作为最终打印实现。
- 不要重写 Windows GDI / WebView2 / BitmapOps 打印核心。
- 不要重新设计模板 JSON Schema。
- 不要绕过 LePrint 本地服务直接访问系统打印机。
- 不要把 Token、证书私钥、AI API Key 或完整敏感业务数据写入日志。

实现完成后，请给出验收说明：服务未启动、模板列表、模板编辑、预览、测试打印、批量打印、打印机管理、错误处理和进度订阅是否可用。
```

如果目标系统无法直接访问 GitHub 文档，可以把本文档内容复制给 AI，并要求它严格按本文档执行。

## 验收清单

集成完成后，至少按以下清单验收：

- 可以配置或默认连接 `http://127.0.0.1:17888/api/v1`。
- LePrint 未运行时，目标系统能给出明确中文提示。
- 可以读取并刷新打印机列表。
- 可以显示打印机状态、默认打印机、驱动和端口。
- 可以打开打印首选项和打印机属性。
- 可以读取打印机纸张和 DPI 能力。
- 可以读取模板列表。
- 可以新建、改名、复制、删除模板。
- 可以导入和导出模板。
- 可以编辑结构化模板的 `text`、`qrcode`、`barcode`、`rect` 组件。
- 可以编辑 HTML 模板的 `html.content` 和 `html.css`。
- 可以编辑模板测试数据，并支持对象和对象数组。
- 可以保存模板，并正确处理 `INVALID_TEMPLATE`。
- 可以调用预览接口并显示 PNG。
- 可以设置模板默认打印机、纸张、DPI、缩放、贴放位置和偏移。
- 可以提交测试打印任务。
- 可以提交批量打印任务。
- 可以显示打印任务状态和进度。
- 可以在 WebSocket 失败时轮询任务状态。
- 可以读取打印历史。
- 可以基于历史记录重打。
- 破坏性操作有二次确认。
- 目标系统没有引入 Electron。
- 目标系统没有把 `window.print()` 作为最终打印实现。
- 目标系统没有重写 LePrint 的 WebView2、BitmapOps 或 GDI 打印核心。
- 目标系统没有记录 Token、密钥或完整敏感业务数据。

只要以上验收项通过，说明目标系统已经把 LePrint 的模板编辑、模板管理和打印操作能力成功重构进自己的 UI，同时保留了 LePrint 的稳定打印内核。
