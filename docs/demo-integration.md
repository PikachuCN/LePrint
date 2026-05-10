# Demo 接入说明

第三方系统后续可以通过本地服务接入标签打印能力。当前最小可用接口为健康检查。

```js
const response = await fetch("http://127.0.0.1:17888/api/v1/health");
const health = await response.json();
console.log(health);
```

完整 Demo 会在后续里程碑中补齐打印机列表、模板预览、创建打印任务和 WebSocket 进度订阅。

## 内置 Demo 页面

程序运行后，可以通过以下地址打开内置 Demo：

```text
http://127.0.0.1:17888/demo
```

该页面由 exe 内置的本地 API 服务返回，不要求用户在 exe 旁边额外复制 Demo 文件。

## 服务信息

```js
const response = await fetch("http://127.0.0.1:17888/api/v1/service/info");
const info = await response.json();
console.log(info.deepLink, info.portable, info.singleExe);
```
