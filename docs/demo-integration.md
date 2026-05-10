# Demo 接入说明

第三方系统可以通过本地服务接入标签打印能力。程序运行后打开：

```text
http://127.0.0.1:17888/demo
```

该页面由 exe 内置的本地 API 服务返回，不要求用户在 exe 旁边额外复制 Demo 文件。

## JS SDK 示例

```js
import { LabelPrintClient } from "http://127.0.0.1:17888/demo/js/label-print-client.js";

const client = new LabelPrintClient({
  baseUrl: "http://127.0.0.1:17888/api/v1",
  token: ""
});

await client.health();
const printers = await client.getPrinters();
const templates = await client.getTemplates();

const preview = await client.preview({
  templateId: templates.items[0].id,
  data: {
    assetCode: "FA-2026-0001",
    assetName: "ThinkPad X1",
    department: "IT 部门"
  },
  options: {
    debugGrid: true
  }
});

document.querySelector("img").src = preview.dataUrl;

const job = await client.print({
  printerName: printers.items[0].name,
  templateId: templates.items[0].id,
  copies: 1,
  data: [
    {
      assetCode: "FA-2026-0001",
      assetName: "ThinkPad X1",
      department: "IT 部门"
    }
  ]
});

client.onJobUpdated(job.jobId, (event) => {
  console.log(event);
});
```

## 客户端未运行

如果无法连接 `http://127.0.0.1:17888/api/v1/health`，请提示用户启动 `label-print-server.exe`。如果用户已注册 URL Scheme，可以提供：

```html
<a href="labelprint://open">启动标签打印服务</a>
```

可以通过本地服务读取协议注册状态：

```js
const response = await fetch("http://127.0.0.1:17888/api/v1/service/url-scheme");
const status = await response.json();

if (status.registered) {
  location.href = status.deepLink;
}
```

URL Scheme 注册由用户在客户端设置页主动触发，第三方网页不要静默替用户修改系统配置。

## Demo 当前能力

- 检查服务是否运行。
- 获取打印机列表。
- 获取模板列表。
- 输入测试 JSON 数据。
- 预览 PNG。
- 创建打印任务。
- 订阅 WebSocket 进度事件。
