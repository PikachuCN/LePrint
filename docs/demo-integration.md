# Demo 接入说明

第三方系统后续可以通过本地服务接入标签打印能力。当前最小可用接口为健康检查。

```js
const response = await fetch("http://127.0.0.1:17888/api/v1/health");
const health = await response.json();
console.log(health);
```

完整 Demo 会在后续里程碑中补齐打印机列表、模板预览、创建打印任务和 WebSocket 进度订阅。
