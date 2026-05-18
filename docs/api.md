# API 文档初稿

基础地址：

```text
http://127.0.0.1:17888/api/v1
```

HTTPS、WSS、Token 鉴权和远程访问会在后续里程碑中实现。默认仅监听 `127.0.0.1`。

当前版本已预留 Token 鉴权框架：当本地配置中的 `security.token` 为空时，本机接口允许无 Token 访问；当配置了 Token 后，受保护接口需要传入：

```http
Authorization: Bearer <token>
```

`/health`、`/service/info`、`/service/overview` 和 `/demo` 用于服务发现、总览诊断和接入说明，当前允许无 Token 访问。
`/service/url-scheme` 系列接口用于本机设置页主动注册或注销 `labelprint://open`，只写入当前用户注册表。
`/openapi.json` 返回随 exe 内置的 OpenAPI 3.1 接口描述，便于第三方系统或其他 AI 编程工具自动读取接口契约。

## 统一错误响应

主要业务接口会返回统一 JSON 错误结构。当前已接入打印机、模板、预览、最终 PNG 导出和打印任务等常用路径；少量服务设置类接口仍会逐步迁移。

```json
{
  "ok": false,
  "error": {
    "code": "INTERNAL_ERROR",
    "message": "服务内部错误",
    "details": {}
  }
}
```

`details` 用于放置不含敏感数据的定位信息，例如：

```json
{
  "ok": false,
  "error": {
    "code": "TEMPLATE_NOT_FOUND",
    "message": "未找到模板",
    "details": {
      "templateId": "asset-50x30"
    }
  }
}
```

## GET /openapi.json

读取内置 OpenAPI 3.1 JSON。该接口描述随单文件 exe 一起发布，不依赖外部文档文件；它覆盖当前已实现的服务、打印机、模板、渲染、打印任务、历史、校准、AI mock 和 WebSocket 事件入口。

请求示例：

```http
GET /api/v1/openapi.json HTTP/1.1
Host: 127.0.0.1:17888
```

响应示例：

```json
{
  "openapi": "3.1.0",
  "info": {
    "title": "LePrint 本地标签打印 API",
    "version": "0.1.0"
  },
  "servers": [
    {
      "url": "http://127.0.0.1:17888/api/v1"
    }
  ],
  "paths": {
    "/health": {},
    "/print/jobs": {}
  }
}
```

说明：

- 文档中的 schema 会随代码维护，用于快速接入和自动化测试生成。
- 详细模板组件字段仍以 `docs/template-schema.md` 为准。
- WebSocket 在 OpenAPI 中以 `/events` 升级入口描述，实际连接地址为 `ws://127.0.0.1:17888/api/v1/events`。

## GET /health

用于检查本地服务是否已经启动。

请求示例：

```http
GET /api/v1/health HTTP/1.1
Host: 127.0.0.1:17888
```

响应示例：

```json
{
  "ok": true,
  "version": "0.1.0",
  "app": "LePrint",
  "serverTime": "2026-05-10T12:00:00Z"
}
```

字段说明：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `ok` | boolean | 服务是否可用 |
| `version` | string | 当前程序版本 |
| `app` | string | 应用标识 |
| `serverTime` | string | 服务端当前时间 |

## GET /service/info

用于读取本地服务的运行协议、端口、便携模式和桌面能力。

请求示例：

```http
GET /api/v1/service/info HTTP/1.1
Host: 127.0.0.1:17888
```

响应示例：

```json
{
  "version": "0.1.0",
  "protocols": ["http", "ws"],
  "host": "127.0.0.1",
  "port": 17888,
  "httpsEnabled": false,
  "wssEnabled": false,
  "deepLink": "labelprint://open",
  "portable": true,
  "singleExe": true,
  "webview": "WebView2",
  "platform": "windows"
}
```

字段说明：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `version` | string | 当前程序版本 |
| `protocols` | string[] | 当前启用的协议 |
| `host` | string | HTTP 监听地址 |
| `port` | number | HTTP 监听端口 |
| `httpsEnabled` | boolean | HTTPS 是否启用 |
| `wssEnabled` | boolean | WSS 是否启用 |
| `deepLink` | string | URL Scheme 入口 |
| `portable` | boolean | 是否按便携模式运行 |
| `singleExe` | boolean | 是否以单文件 exe 为主交付目标 |
| `webview` | string | 桌面 WebView 类型 |
| `platform` | string | 当前平台 |

## GET /service/overview

读取服务总览与打印机诊断信息，供桌面端“服务总览”页面和第三方运维面板使用。

请求示例：

```http
GET /api/v1/service/overview HTTP/1.1
Host: 127.0.0.1:17888
```

响应示例：

```json
{
  "service": {
    "version": "0.1.0",
    "baseUrl": "http://127.0.0.1:17888/api/v1",
    "host": "127.0.0.1",
    "port": 17888,
    "portable": true,
    "singleExe": true,
    "webview": "WebView2",
    "platform": "windows",
    "startedAt": "2026-05-19T01:00:00Z",
    "serverTime": "2026-05-19T01:05:00Z"
  },
  "printers": {
    "total": 2,
    "ready": 1,
    "warning": 1,
    "offline": 0,
    "defaultPrinter": "Xprinter XP-D35E",
    "abnormal": [
      {
        "name": "Xprinter XP-D35E",
        "isDefault": true,
        "driverName": "Xprinter",
        "portName": "USB001",
        "status": "error",
        "statusFlags": ["paperOut"],
        "statusMessages": ["缺纸"],
        "queueJobCount": 1
      }
    ]
  },
  "printerQueue": {
    "totalJobs": 1,
    "errorJobs": 1,
    "pausedJobs": 0,
    "printingJobs": 0,
    "blockedJobs": 0,
    "activeLeprintJobs": 1,
    "jobs": [
      {
        "printerName": "Xprinter XP-D35E",
        "jobId": 12,
        "documentName": "LePrint job_1788888888888",
        "status": "error",
        "statusFlags": ["paperOut"],
        "statusMessages": ["缺纸"],
        "statusText": "Paper out",
        "totalPages": 1,
        "pagesPrinted": 0,
        "leprintJobId": "job_1788888888888"
      }
    ],
    "readError": null
  },
  "history": {
    "todayTotal": 8,
    "todayCompleted": 7,
    "todayFailed": 1,
    "todayCancelled": 0,
    "successRate": 0.875,
    "recentFailures": []
  },
  "templates": {
    "total": 4,
    "structured": 3,
    "html": 1,
    "withPrintSettings": 2
  }
}
```

字段说明：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `service` | object | 服务版本、地址、启动时间和运行能力 |
| `printers` | object | 打印机数量、默认打印机和异常打印机列表 |
| `printerQueue` | object | Windows 打印队列统计和需要关注的作业 |
| `history` | object | 今日打印量、成功率和最近失败记录 |
| `templates` | object | 模板数量和已保存默认打印设置的模板数量 |

打印机错误读取说明：

- `statusFlags` 来自 Windows `PRINTER_INFO_2.Status` 或 `JOB_INFO_1W.Status` 状态位，常见值包括 `offline`、`paused`、`paperOut`、`paperJam`、`paperProblem`、`doorOpen`、`userIntervention`、`blocked`、`error`。
- `statusMessages` 是服务端转换后的中文说明，例如“离线”“缺纸”“卡纸”“需要用户处理”。
- `statusText` 是 Windows 队列作业可能返回的驱动文本。不同标签机驱动返回能力不同，可能为空。
- 如果 Windows 或驱动只返回粗略错误，服务会展示“Windows 未返回详细原因”，不会承诺读取驱动未上报的硬件私有错误。

## GET /service/url-scheme

读取 `labelprint://open` 的当前注册状态。Windows 版读取 `HKCU\Software\Classes\labelprint`，不需要管理员权限。

请求示例：

```http
GET /api/v1/service/url-scheme HTTP/1.1
Host: 127.0.0.1:17888
```

响应示例：

```json
{
  "scheme": "labelprint",
  "deepLink": "labelprint://open",
  "registered": true,
  "commandMatchesCurrentExecutable": true,
  "command": "\"C:\\Tools\\label-print-server.exe\" \"%1\"",
  "expectedCommand": "\"C:\\Tools\\label-print-server.exe\" \"%1\"",
  "executablePath": "C:\\Tools\\label-print-server.exe",
  "supported": true
}
```

字段说明：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `scheme` | string | 协议名 |
| `deepLink` | string | 推荐启动链接 |
| `registered` | boolean | 当前用户是否已注册协议 |
| `commandMatchesCurrentExecutable` | boolean | 注册命令是否指向当前运行的 exe |
| `command` | string \| null | 注册表中读取到的启动命令 |
| `expectedCommand` | string \| null | 当前 exe 期望写入的启动命令 |
| `executablePath` | string \| null | 当前运行的 exe 路径 |
| `supported` | boolean | 当前平台是否支持该操作 |

## POST /service/url-scheme/register

注册 `labelprint://open` 到当前运行的 exe。该接口写入 `HKCU`，不会写入 `HKLM`，不会要求管理员权限。

请求示例：

```http
POST /api/v1/service/url-scheme/register HTTP/1.1
Host: 127.0.0.1:17888
```

响应示例同 `GET /service/url-scheme`。

## POST /service/url-scheme/unregister

注销当前用户下的 `labelprint://open` 注册信息。

请求示例：

```http
POST /api/v1/service/url-scheme/unregister HTTP/1.1
Host: 127.0.0.1:17888
```

响应示例同 `GET /service/url-scheme`，注销后 `registered` 为 `false`。

## 后续 API 规划

后续将补充：

- `POST /printers/{printerName}/papers/custom`
- `POST /print/jobs`
- `GET /print/jobs/{jobId}`
- `DELETE /print/jobs/{jobId}`

## WS /events

打印任务事件通道。当前版本已经建立 WebSocket 路由框架，后续打印队列实现后会推送任务状态。

连接示例：

```text
ws://127.0.0.1:17888/api/v1/events
```

后续事件示例：

```json
{
  "type": "print.job.updated",
  "jobId": "job_01HX000001",
  "status": "rendering",
  "progress": {
    "rendered": 1,
    "printed": 0,
    "total": 2
  }
}
```

当前打印任务会推送 `print.job.updated` 和 `print.job.failed`，事件包含 `jobId`、`status`、`progress.rendered`、`progress.printed` 和 `progress.total`。

## GET /printers

读取 Windows 打印机列表。

请求示例：

```http
GET /api/v1/printers HTTP/1.1
Host: 127.0.0.1:17888
```

响应示例：

```json
{
  "items": [
    {
      "name": "Microsoft Print to PDF",
      "isDefault": true,
      "driverName": "Microsoft Print To PDF",
      "portName": "PORTPROMPT:",
      "status": "ready",
      "statusFlags": [],
      "statusMessages": [],
      "queueJobCount": 0
    }
  ]
}
```

字段说明：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `status` | string | 兼容旧版的粗粒度状态：`ready`、`paused`、`printing`、`offline`、`error`、`unknown` |
| `statusFlags` | string[] | Windows 原始状态位转换后的英文标识 |
| `statusMessages` | string[] | 适合 UI 展示的中文状态说明 |
| `queueJobCount` | number | Windows 打印队列中当前作业数量 |

## GET /printers/{printerName}/capabilities

读取打印机能力。当前版本会优先读取驱动纸张、DPI 和可打印区域；读取失败时回退到保守默认纸张。

请求示例：

```http
GET /api/v1/printers/Microsoft%20Print%20to%20PDF/capabilities HTTP/1.1
Host: 127.0.0.1:17888
```

响应示例：

```json
{
  "name": "Microsoft Print to PDF",
  "dpi": {
    "x": 203,
    "y": 203
  },
  "papers": [
    {
      "id": "label_50x30",
      "name": "50mm x 30mm",
      "widthMm": 50,
      "heightMm": 30,
      "source": "default"
    }
  ],
  "printableArea": {
    "leftMm": 0,
    "topMm": 0,
    "widthMm": 50,
    "heightMm": 30
  },
  "supportsCustomPaper": false
}
```

## POST /printers/{printerName}/preferences/open

打开指定打印机的 Windows“打印首选项”对话框。该接口会先确认打印机存在，然后通过系统 `printui.dll,PrintUIEntry /e` 拉起驱动首选项窗口；接口只表示已发起打开请求，不代表用户保存了设置。

请求示例：

```http
POST /api/v1/printers/Xprinter%20XP-D35E/preferences/open HTTP/1.1
Host: 127.0.0.1:17888
```

响应示例：

```json
{
  "printerName": "Xprinter XP-D35E",
  "dialog": "preferences"
}
```

## POST /printers/{printerName}/properties/open

打开指定打印机的 Windows“打印机属性”对话框。该入口用于查看和编辑端口、共享、驱动高级设置等系统属性；部分属性可能需要当前 Windows 用户拥有相应权限。

请求示例：

```http
POST /api/v1/printers/Xprinter%20XP-D35E/properties/open HTTP/1.1
Host: 127.0.0.1:17888
```

响应示例：

```json
{
  "printerName": "Xprinter XP-D35E",
  "dialog": "properties"
}
```

## GET /templates

读取模板列表。首次启动会自动写入内置固定资产模板 `asset-50x30`。

请求示例：

```http
GET /api/v1/templates HTTP/1.1
Host: 127.0.0.1:17888
```

响应示例：

```json
{
  "items": [
    {
      "id": "asset-50x30",
      "name": "固定资产标签 50x30",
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
      "params": [
        {
          "name": "assetCode",
          "type": "string",
          "required": true
        }
      ],
      "components": [],
      "printSettings": {
        "printerName": "Xprinter XP-D35E",
        "paperId": "80x40",
        "paperName": "80mm x 40mm",
        "paperWidthMm": 80,
        "paperHeightMm": 40,
        "dpi": 300,
        "scaleX": 1,
        "scaleY": 1,
        "placement": "center",
        "offsetXmm": 0.2,
        "offsetYmm": -0.1
      },
      "testData": [
        {
          "assetCode": "FA-2026-0001",
          "assetName": "ThinkPad X1",
          "department": "IT 部门"
        }
      ],
      "createdAt": "2026-05-10T12:00:00+08:00",
      "updatedAt": "2026-05-10T12:00:00+08:00"
    }
  ]
}
```

## GET /templates/export

导出全部模板，响应为可再次导入的模板包。

请求示例：

```http
GET /api/v1/templates/export HTTP/1.1
Host: 127.0.0.1:17888
```

响应示例：

```json
{
  "app": "LePrint",
  "schemaVersion": 1,
  "exportedAt": "2026-05-10T16:00:00+08:00",
  "templates": [
    {
      "id": "asset-50x30",
      "name": "固定资产标签 50x30",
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
      "printSettings": {
        "printerName": "Xprinter XP-D35E",
        "paperId": "80x40",
        "paperName": "80mm x 40mm",
        "paperWidthMm": 80,
        "paperHeightMm": 40,
        "dpi": 300,
        "scaleX": 1,
        "scaleY": 1,
        "placement": "center",
        "offsetXmm": 0.2,
        "offsetYmm": -0.1
      },
      "testData": [
        {
          "assetCode": "FA-2026-0001",
          "assetName": "ThinkPad X1",
          "department": "IT 部门"
        }
      ],
      "createdAt": "2026-05-10T12:00:00+08:00",
      "updatedAt": "2026-05-10T12:00:00+08:00"
    }
  ]
}
```

## GET /templates/{templateId}/export

导出单个模板，响应结构同 `GET /templates/export`，但 `templates` 数组只包含目标模板。

请求示例：

```http
GET /api/v1/templates/asset-50x30/export HTTP/1.1
Host: 127.0.0.1:17888
```

## POST /templates/import

导入模板。支持三种请求体：模板包、模板数组、单个模板对象。服务端会逐个校验模板 Schema，默认覆盖同 ID 模板。

请求示例：

```http
POST /api/v1/templates/import HTTP/1.1
Host: 127.0.0.1:17888
Content-Type: application/json
```

```json
{
  "overwrite": true,
  "templates": [
    {
      "id": "asset-50x30-copy",
      "name": "固定资产标签副本",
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
      "printSettings": {
        "printerName": "Xprinter XP-D35E",
        "paperId": "80x40",
        "paperName": "80mm x 40mm",
        "paperWidthMm": 80,
        "paperHeightMm": 40,
        "dpi": 300,
        "scaleX": 1,
        "scaleY": 1,
        "placement": "center",
        "offsetXmm": 0.2,
        "offsetYmm": -0.1
      },
      "testData": [
        {
          "assetCode": "FA-2026-0001",
          "assetName": "ThinkPad X1",
          "department": "IT 部门"
        }
      ],
      "createdAt": "2026-05-10T16:00:00+08:00",
      "updatedAt": "2026-05-10T16:00:00+08:00"
    }
  ]
}
```

响应示例：

```json
{
  "imported": 1,
  "skipped": 0,
  "failed": 0,
  "items": [
    {
      "id": "asset-50x30-copy",
      "name": "固定资产标签副本",
      "status": "imported",
      "message": null
    }
  ]
}
```

当 `overwrite` 为 `false` 且模板 ID 已存在时，该模板会被跳过，`status` 为 `skipped`。

## POST /templates

创建或覆盖模板。当前版本会校验模板基础字段、尺寸、DPI、组件坐标和 HTML 模板内容。

请求示例：

```http
POST /api/v1/templates HTTP/1.1
Host: 127.0.0.1:17888
Content-Type: application/json
```

```json
{
  "id": "simple-50x30",
  "name": "简单标签 50x30",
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
  ],
  "createdAt": "2026-05-10T12:00:00+08:00",
  "updatedAt": "2026-05-10T12:00:00+08:00"
}
```

响应示例：

```json
{
  "id": "simple-50x30",
  "name": "简单标签 50x30",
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
  ],
  "createdAt": "2026-05-10T12:00:00+08:00",
  "updatedAt": "2026-05-10T12:00:00+08:00"
}
```

`testData` 是模板内置测试数据，只允许 JSON 对象数组。模板编辑器会自动加载它，预览默认使用第一条，测试打印按数组批量提交；旧模板缺省该字段时按空数组兼容。

## GET /templates/{templateId}

读取单个模板。

请求示例：

```http
GET /api/v1/templates/asset-50x30 HTTP/1.1
Host: 127.0.0.1:17888
```

响应示例同 `POST /templates`。

## PUT /templates/{templateId}

按路径中的 `templateId` 保存模板。服务端会以路径参数为准覆盖请求体中的 `id`。

请求示例：

```http
PUT /api/v1/templates/asset-50x30 HTTP/1.1
Host: 127.0.0.1:17888
Content-Type: application/json
```

响应示例同 `POST /templates`。

## DELETE /templates/{templateId}

删除模板。

请求示例：

```http
DELETE /api/v1/templates/asset-50x30 HTTP/1.1
Host: 127.0.0.1:17888
```

成功响应：

```http
HTTP/1.1 204 No Content
```

## POST /templates/preview

生成模板预览 PNG。当前版本已经复用模板解析、变量绑定和毫米换算逻辑，并在 Rust 侧生成 PNG dataUrl；后续 WebView2 位图捕获里程碑会把 HTML 到位图的内部实现切换为隐藏 WebView2。

编辑器可以在请求中额外传入 `template` 草稿对象。传入后后端会直接渲染该草稿，不需要先保存到数据库；第三方系统只按 `templateId` 预览已保存模板即可。

请求示例：

```http
POST /api/v1/templates/preview HTTP/1.1
Host: 127.0.0.1:17888
Content-Type: application/json
```

```json
{
  "templateId": "asset-50x30",
  "template": null,
  "data": {
    "assetCode": "FA-2026-0001",
    "assetName": "ThinkPad X1",
    "department": "IT 部门"
  },
  "options": {
    "debugGrid": true,
    "paper": {
      "widthMm": 60,
      "heightMm": 40
    },
    "rotation": 0,
    "mirrorX": false,
    "mirrorY": false,
    "scaleX": 1,
    "scaleY": 1,
    "placement": "topLeft",
    "offsetXmm": 0,
    "offsetYmm": 0
  }
}
```

响应示例：

```json
{
  "imageFormat": "png",
  "widthPx": 480,
  "heightPx": 320,
  "dataUrl": "data:image/png;base64,..."
}
```

字段说明：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `imageFormat` | string | 当前固定为 `png` |
| `widthPx` | number | 最终纸张位图像素宽度；显式传入 `options.paper` 时固定等于纸张宽度换算像素 |
| `heightPx` | number | 最终纸张位图像素高度；显式传入 `options.paper` 时固定等于纸张高度换算像素 |
| `dataUrl` | string | 可直接赋给 `<img src>` 的 PNG dataUrl |

`options` 当前支持调试网格、目标纸张、旋转、镜像、缩放、贴放位置、毫米偏移和像素裁剪。处理顺序是：先按模板自身尺寸渲染标签位图，再对标签位图做裁剪、镜像、旋转、缩放，最后创建最终纸张尺寸的白底位图，并按 `placement + offsetXmm / offsetYmm` 把标签图贴放到纸张画布上。`placement` 默认 `topLeft`，可选 `center`、`bottomRight` 等九宫格位置；`offsetXmm / offsetYmm` 是在该基准位置上继续微调。`options.paper` 是最终纸张尺寸；显式传入后不会被 `scaleX / scaleY` 自动撑大，缩放只改变标签图在纸张上的占用。模板 `40 x 80mm` 在 `rotation: 90` 或 `270` 时推荐纸张为 `80 x 40mm`。如果不传 `options.paper`，后端按旋转/缩放后的标签外接尺寸自动推导纸张。

文本组件的 `style.fontFamily` 用于指定字体，例如 `Microsoft YaHei`、`SimSun`、`SimHei`、`KaiTi`、`FangSong`、`Arial`、`Consolas`。`style.verticalAlign` 支持 `top`、`middle`、`bottom`。预览和打印使用同一套 HTML 生成逻辑，`middle` 会在组件框内垂直居中。

结构化模板的文本、矩形、二维码和条形码组件都支持统一 `style.border`。如果只传 `widthPx`，后端会默认补齐 `color: "#000"` 和 `style: "solid"`；`widthPx: 0` 表示不绘制边框。文本组件 `text` 字段支持轻量行内标记：`++下划线++`、`~~删除线~~`、`^上标^`、`~下标~`。行内标记仅作用于 `text` 字段，单独 `binding` 输出纯文本。

`table` 表格组件当前处于设计阶段，字段、默认值、校验规则和绑定规则见 `docs/template-schema.md`。在运行时 schema 接入前，第三方系统不要向模板 CRUD 或打印接口提交 `type: "table"` 组件；当前 OpenAPI 也不会把 `table` 暴露为可提交枚举。后端会在后续版本扩展校验、渲染和编辑器支持后，再同步开放 API 和 Demo 示例。

## POST /templates/render/export

导出最终渲染 PNG。该接口与预览接口使用同样的请求体，但会把经过 BitmapOps 处理后的 PNG 写入软件目录 `Data/temp/`，并同时返回 `dataUrl` 便于网页下载。

请求示例：

```http
POST /api/v1/templates/render/export HTTP/1.1
Host: 127.0.0.1:17888
Content-Type: application/json
```

```json
{
  "templateId": "asset-50x30",
  "data": {
    "assetCode": "FA-2026-0001",
    "assetName": "ThinkPad X1",
    "department": "IT 部门"
  },
  "options": {
    "debugGrid": true,
    "paper": {
      "widthMm": 60,
      "heightMm": 40
    },
    "rotation": 0,
    "mirrorX": false,
    "mirrorY": false
  }
}
```

响应示例：

```json
{
  "imageFormat": "png",
  "widthPx": 480,
  "heightPx": 320,
  "fileName": "render-asset-50x30-1788888888888.png",
  "path": "C:\\Tools\\LePrint\\Data\\temp\\render-asset-50x30-1788888888888.png",
  "dataUrl": "data:image/png;base64,..."
}
```

该接口主要用于打印调试、校准和问题排查。当前 PNG 仍由 Rust GDI 预览画布生成；后续隐藏 WebView2 捕获接入后会切换为真实 WebView2 渲染位图。

## POST /print/jobs

创建打印任务。当前版本会先写入内存任务队列并立即返回 `queued`，后台执行渲染、BitmapOps 和 Windows GDI 打印；进度会通过 WebSocket 推送并写入历史记录。`data` 是数组，传入多条对象时会按顺序批量渲染和打印。批量数据会作为一个 Windows GDI 打印文档提交，每条数据和每份副本对应文档中的一页，避免为每张标签连续创建独立 Windows 打印作业。`copies` 表示每条数据打印几份，因此最终标签张数为 `data.length * copies`。

请求示例：

```http
POST /api/v1/print/jobs HTTP/1.1
Host: 127.0.0.1:17888
Content-Type: application/json
```

```json
{
  "printerName": "Microsoft Print to PDF",
  "templateId": "asset-50x30",
  "copies": 2,
  "data": [
    {
      "assetCode": "FA-2026-0001",
      "assetName": "ThinkPad X1",
      "department": "IT 部门"
    },
    {
      "assetCode": "FA-2026-0002",
      "assetName": "显示器 27 寸",
      "department": "财务部"
    }
  ],
  "options": {
    "debugGrid": false,
    "paper": {
      "widthMm": 50,
      "heightMm": 30
    },
    "dpi": 203,
    "submitMode": "monochromeOnly",
    "placement": "center",
    "rotation": 0,
    "mirrorX": false,
    "mirrorY": false
  }
}
```

上面的示例会打印 `2 条数据 * 2 份 = 4 张标签`。如果只传入一个对象，也建议包在数组中；本地 UI 的“批量打印”页面允许粘贴对象数组并设置每条份数。

直接传 HTML 的请求示例：

```json
{
  "printerName": "Microsoft Print to PDF",
  "html": "<div class=\"label\"><div class=\"title\">{{title}}</div><div>{{receiver.name}}</div></div>",
  "css": ".label{width:100%;height:100%;padding:4mm;font-family:\"Microsoft YaHei\"}.title{font-weight:700;font-size:14pt;}",
  "copies": 1,
  "data": [
    {
      "title": "快递面单",
      "receiver": {
        "name": "张三"
      }
    },
    {
      "title": "快递面单",
      "receiver": {
        "name": "李四"
      }
    }
  ],
  "options": {
    "paper": {
      "widthMm": 80,
      "heightMm": 40
    },
    "dpi": 203
  }
}
```

响应示例：

```json
{
  "jobId": "job_1788888888888",
  "status": "queued",
  "totalItems": 2,
  "copies": 1
}
```

`templateId` 和 `html` 二选一。使用已保存的 HTML 模板时传 `templateId`；临时 HTML 打印可直接传 `html` 和可选 `css`。HTML 内容支持 `{{field}}` 和 `{{receiver.name}}` 变量语法，默认会阻止 `<script>` 和 `javascript:` 这类高风险内容。

`printerName` 通常应由调用方显式传入；如果使用 `templateId` 且请求中省略或传入空字符串，后端会尝试使用模板 `printSettings.printerName`。如果模板也没有默认打印机，则返回 `INVALID_DATA`。

`options.paper` 是本次打印任务的目标纸张尺寸，不会改变模板尺寸。打印链路会先按模板自身物理尺寸渲染标签图，再应用裁剪、旋转、镜像、缩放，最后贴放到最终纸张位图。显式传入 `options.paper` 时，校准缩放不会改变纸张宽高；若未传 `options.paper`，并且模板保存了 `printSettings.paperWidthMm / paperHeightMm`，后端会优先使用模板默认纸张；如果两者都没有，后端按旋转/缩放后的标签外接尺寸推导纸张。

模板也可以保存默认校准参数：`printSettings.scaleX`、`printSettings.scaleY`、`printSettings.placement`、`printSettings.offsetXmm` 和 `printSettings.offsetYmm`。打印请求未显式传入对应 `options` 字段时，后端会自动套用模板默认值；显式请求仍然优先。模板编辑器预览、测试打印、调试校准页和批量打印页都会使用这组默认值。

`options.placement` 表示标签图贴放到最终纸张画布的基准位置，默认 `topLeft`。当标签小于纸张时，可以传 `center` 居中、`bottomRight` 靠右下等；`offsetXmm / offsetYmm` 会在该位置基础上继续偏移。若标签和纸张同尺寸，偏移会表现为边缘裁切，建议用比标签更大的纸张或开启调试网格观察。

`options.dpi` 是本次打印渲染 DPI。显式传入时优先使用请求值；未传时优先使用模板 `printSettings.dpi`；仍未设置时读取目标打印机能力中的 DPI；最后才回退模板 `size.dpi`。建议在模板编辑器中绑定默认打印机和纸张，让 300dpi 标签机从模板开始就按 300dpi 渲染，避免最终 GDI 阶段放大 203dpi 位图导致边缘变糊。

`options.submitMode` 用于排查不同标签机驱动对 GDI 位图、基础线段和 Chromium 打印系统的兼容性，默认是 `monochromeOnly`，优先保证连续打印稳定：

- `monochromeOnly`：只绘制黑白线段，连续打印最稳定，适合标签、二维码、条码和黑白文字。
- `bitmapOnly`：只提交 `StretchDIBits` 位图，字体边缘通常更清晰，但部分标签机驱动可能第二次开始白纸。
- `compatibility`：先提交位图，再叠加黑白线段，仅作为诊断模式保留；对部分驱动可能出现乱码或队列错误。
- `chromiumBitmap`：把 BitmapOps 后的最终纸张 PNG 包成自包含 HTML，交给 WebView2/Chromium 打印系统，作为实验兼容模式用于对比测试。

后端会在真正提交打印作业前读取打印机状态。若打印机处于 `paused`、`offline` 或 `error`，任务会失败并返回中文提示，不会继续向 Windows 队列提交新作业；`ready`、`printing` 和部分驱动只能返回的 `unknown` 状态允许继续提交。

创建打印 DC 前会通过 `OpenPrinterW` 和 `DocumentPropertiesW` 读取驱动默认 `DEVMODE`，再设置自定义纸张宽高和方向，单位由毫米换算为 Windows 要求的 0.1mm，并交给驱动合并校验。GDI 绘制时会读取打印机 `LOGPIXELSX / LOGPIXELSY`，按最终纸张物理尺寸换算目标设备像素，并从驱动声明的可打印原点绘制，避免模板 DPI 和打印机 DPI 不一致导致压缩或拉伸。不同打印机驱动对自定义纸张支持差异很大，如果驱动拒绝该尺寸，任务可能返回 GDI 相关错误或仍按驱动默认纸张输出。

## POST /printers/{printerName}/queue/clear

清空指定打印机的 Windows 打印队列。接口会枚举当前队列作业，并对每个作业调用 Windows `SetJobW(..., JOB_CONTROL_DELETE)`。已经进入打印机设备内部缓存的内容可能无法撤回。

请求示例：

```http
POST /api/v1/printers/Xprinter%20XP-D35E/queue/clear HTTP/1.1
Host: 127.0.0.1:17888
```

响应示例：

```json
{
  "printerName": "Xprinter XP-D35E",
  "deleted": 2
}
```

如果当前用户没有权限、打印机队列无法打开，或部分作业被驱动拒绝删除，会返回统一错误响应。清空队列是破坏性操作，UI 必须先让用户确认。

## GET /print/jobs/{jobId}

查询打印任务状态。运行中的任务优先读取内存队列；任务完成、失败或取消后读取 SQLite 中的最终记录。

请求示例：

```http
GET /api/v1/print/jobs/job_1788888888888 HTTP/1.1
Host: 127.0.0.1:17888
```

响应示例：

```json
{
  "jobId": "job_1788888888888",
  "status": "printing",
  "progress": {
    "rendered": 1,
    "printed": 0,
    "total": 2
  },
  "printerName": "Microsoft Print to PDF",
  "createdAt": "2026-05-10T16:30:00+08:00",
  "updatedAt": "2026-05-10T16:30:02+08:00",
  "message": null
}
```

## DELETE /print/jobs/{jobId}

取消打印任务。队列中的任务会被标记为 `cancelled`，后台 worker 会在每个标签渲染或打印之间检查取消标记并停止后续数据。已经提交给 Windows spooler 的单页 GDI 任务仍受驱动限制，不能保证立刻中断。

请求示例：

```http
DELETE /api/v1/print/jobs/job_1788888888888 HTTP/1.1
Host: 127.0.0.1:17888
```

成功响应：

```http
HTTP/1.1 204 No Content
```

## GET /print/history

分页读取打印历史。

请求示例：

```http
GET /api/v1/print/history?page=1&pageSize=20 HTTP/1.1
Host: 127.0.0.1:17888
```

响应示例：

```json
{
  "items": [
    {
      "id": 1,
      "jobId": "job_1788888888888",
      "printerName": "Microsoft Print to PDF",
      "templateId": "asset-50x30",
      "status": "completed",
      "summaryJson": "{\"totalItems\":1,\"renderedItems\":1,\"printedItems\":1,\"copies\":1}",
      "createdAt": "2026-05-10T14:00:00+08:00"
    }
  ],
  "page": 1,
  "pageSize": 20
}
```

## DELETE /print/history

清空全部打印历史。该操作只删除历史列表记录，不会删除打印任务表中的任务状态，也不会影响当前正在执行的打印队列。

请求示例：

```http
DELETE /api/v1/print/history HTTP/1.1
Host: 127.0.0.1:17888
```

响应示例：

```json
{
  "deleted": 12
}
```

## DELETE /print/history/{historyId}

删除单条打印历史。删除后无法再从这条历史记录发起重打。

请求示例：

```http
DELETE /api/v1/print/history/1 HTTP/1.1
Host: 127.0.0.1:17888
```

成功响应：

```http
HTTP/1.1 204 No Content
```

## POST /print/history/{historyId}/reprint

基于某条历史记录的原始请求重新创建打印任务。新任务会进入内存队列并返回新的 `jobId`。

请求示例：

```http
POST /api/v1/print/history/1/reprint HTTP/1.1
Host: 127.0.0.1:17888
```

响应示例：

```json
{
  "jobId": "job_1788888889999",
  "status": "queued",
  "totalItems": 1,
  "copies": 1
}
```

## GET /calibrations

读取某台打印机在某个纸张和 DPI 下的校准参数。不存在时返回默认参数。

请求示例：

```http
GET /api/v1/calibrations?printerName=Microsoft%20Print%20to%20PDF&paperKey=50x30&dpi=203 HTTP/1.1
Host: 127.0.0.1:17888
```

响应示例：

```json
{
  "printerName": "Microsoft Print to PDF",
  "paperKey": "50x30",
  "dpi": 203,
  "offsetXmm": 0,
  "offsetYmm": 0,
  "scaleX": 1,
  "scaleY": 1,
  "placement": "topLeft",
  "rotation": 0,
  "mirrorX": false,
  "mirrorY": false,
  "updatedAt": "2026-05-10T17:00:00+08:00"
}
```

## PUT /calibrations

保存某台打印机在某个纸张和 DPI 下的校准参数。

请求示例：

```http
PUT /api/v1/calibrations HTTP/1.1
Host: 127.0.0.1:17888
Content-Type: application/json
```

```json
{
  "printerName": "Microsoft Print to PDF",
  "paperKey": "50x30",
  "dpi": 203,
  "offsetXmm": 0.2,
  "offsetYmm": -0.1,
  "scaleX": 1,
  "scaleY": 1,
  "placement": "center",
  "rotation": 0,
  "mirrorX": false,
  "mirrorY": false,
  "updatedAt": "2026-05-10T17:00:00+08:00"
}
```

响应示例同请求体。`scaleX` 和 `scaleY` 必须大于 `0`，`placement` 支持九宫格位置，`rotation` 仅支持 `0`、`90`、`180`、`270`。

## GET /ai/settings

读取 AI provider 配置状态。接口不会返回 API Key 明文，只返回 `hasApiKey`。

响应示例：

```json
{
  "enabled": false,
  "baseUrl": "https://api.openai.com/v1",
  "model": "gpt-4.1-mini",
  "hasApiKey": false,
  "timeoutSecs": 30
}
```

## PUT /ai/settings

保存 OpenAI-compatible provider 配置。`apiKey` 仅写入本机软件目录 `Data/config.json`，不会写入日志或响应；留空或省略表示沿用已保存密钥。

请求示例：

```json
{
  "enabled": true,
  "baseUrl": "https://api.openai.com/v1",
  "model": "gpt-4.1-mini",
  "apiKey": "sk-***",
  "timeoutSecs": 30
}
```

响应示例同 `GET /ai/settings`。

## POST /ai/templates/generate

根据场景和字段生成模板。默认使用本地 mock 生成器；当 `PUT /ai/settings` 启用 provider 且配置完整时，会调用 OpenAI-compatible `/chat/completions`。无论来源是 mock 还是 provider，生成结果都会通过后端模板校验，且 AI 只能生成模板 JSON。

请求示例：

```http
POST /api/v1/ai/templates/generate HTTP/1.1
Host: 127.0.0.1:17888
Content-Type: application/json
```

```json
{
  "scenario": "固定资产标签",
  "labelSize": {
    "widthMm": 50,
    "heightMm": 30
  },
  "fields": [
    {
      "name": "assetCode",
      "label": "资产编号",
      "type": "string"
    },
    {
      "name": "assetName",
      "label": "资产名称",
      "type": "string"
    }
  ],
  "requirements": "包含二维码，资产编号加粗，整体简洁"
}
```

响应示例：

```json
{
  "template": {
    "id": "ai-1788888888888",
    "name": "固定资产标签 50x30",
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
    "createdAt": "2026-05-10T15:00:00+08:00",
    "updatedAt": "2026-05-10T15:00:00+08:00"
  },
  "source": "mock"
}
```

## 错误码初稿

| 错误码 | 含义 |
| --- | --- |
| `SERVICE_NOT_READY` | 服务尚未准备完成 |
| `UNAUTHORIZED` | Token 缺失或无效 |
| `FORBIDDEN_ORIGIN` | 来源不在允许列表中 |
| `INVALID_TEMPLATE` | 模板结构或内容无效 |
| `INVALID_DATA` | 打印数据无效 |
| `TEMPLATE_NOT_FOUND` | 未找到模板 |
| `PRINTER_NOT_FOUND` | 未找到打印机 |
| `PRINTER_OFFLINE` | 打印机离线 |
| `PAPER_NOT_SUPPORTED` | 纸张不受支持 |
| `CUSTOM_PAPER_FAILED` | 自定义纸张创建失败 |
| `WEBVIEW2_NOT_FOUND` | 未检测到 WebView2 Runtime |
| `WEBVIEW2_INSTALL_FAILED` | WebView2 Runtime 安装失败 |
| `RENDER_TIMEOUT` | 渲染超时 |
| `WEBVIEW_CAPTURE_FAILED` | WebView2 捕获位图失败 |
| `BITMAP_PROCESS_FAILED` | 位图处理失败 |
| `GDI_START_DOC_FAILED` | GDI StartDoc 失败 |
| `GDI_START_PAGE_FAILED` | GDI StartPage 失败 |
| `GDI_DRAW_FAILED` | GDI 绘制失败 |
| `GDI_END_DOC_FAILED` | GDI EndDoc 失败 |
| `JOB_CANCELLED` | 打印任务已取消 |
| `INTERNAL_ERROR` | 内部错误 |
