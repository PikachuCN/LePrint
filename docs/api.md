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

`/health`、`/service/info` 和 `/demo` 用于服务发现和接入说明，当前允许无 Token 访问。

## 统一错误响应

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
  "app": "label-print-server",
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

## 后续 API 规划

后续将补充：

- `GET /printers`
- `GET /printers/{printerName}/capabilities`
- `POST /printers/{printerName}/papers/custom`
- `GET /templates`
- `POST /templates`
- `POST /templates/preview`
- `POST /print/jobs`
- `GET /print/jobs/{jobId}`
- `DELETE /print/jobs/{jobId}`
- `GET /print/history`
- `POST /ai/templates/generate`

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
      "status": "ready"
    }
  ]
}
```

## GET /printers/{printerName}/capabilities

读取打印机能力。当前版本先返回保守默认能力，后续会接入驱动纸张、DPI 和可打印区域。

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
