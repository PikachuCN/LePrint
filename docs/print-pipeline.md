# 打印链路文档

核心打印链路固定为：

```text
Template/Data → HTML → WebView2 隐藏渲染 → Bitmap 位图 → 旋转/镜像/缩放/偏移 → Windows GDI 打印
```

禁止使用浏览器 `print()` 作为最终打印实现。

## 当前阶段

当前版本已经实现模板到 HTML 的基础构建、变量绑定、二维码 SVG 生成，以及 `POST /api/v1/templates/preview` 的 PNG 预览输出。预览 PNG 目前由 Rust 侧离屏 GDI 画布生成，用于先稳定 API 结构、毫米到像素换算和调试网格。

结构化文本组件支持 `autoFit`。HTML 路径会注入浏览器测量脚本，并在字体和自动缩放完成后设置 `window.__LABEL_READY__ = true`；当前 GDI 预览路径也使用相同的最小/最大字号语义做二分测量，避免长资产名称或面单字段直接溢出标签框。

当前 BitmapOps 已支持：

- `rotation`：`0`、`90`、`180`、`270`
- `mirrorX`
- `mirrorY`
- `scaleX`
- `scaleY`
- `offsetXmm`
- `offsetYmm`
- `crop`
- `debugGrid`

调试页已接入最终 PNG 导出能力。`POST /api/v1/templates/render/export` 会把当前渲染结果写入 `%TEMP%/LabelPrintServer/`，同时返回 `dataUrl`，便于对比预览图、最终位图和实际打印输出。

## Windows GDI 打印

当前版本已实现第一版 GDI 位图打印：

1. 根据打印机名调用 `CreateDCW`。
2. 使用 `StartDocW` 创建打印文档。
3. 对每份副本调用 `StartPage`。
4. 将 RGBA 位图转换为 BGRA DIB。
5. 使用 `StretchDIBits` 绘制到打印 DC。
6. 调用 `EndPage` 和 `EndDoc` 完成任务。

当前限制：

- 暂未设置自定义纸张 `DEVMODE`。
- 暂未接入真实队列进度。
- 暂未实现可靠取消已进入 Windows spooler 的任务。
- HTML 模板打印仍等待隐藏 WebView2 捕获里程碑补齐真实渲染。

后续 Milestone 10 会把最终预览和打印前位图捕获切换为隐藏 WebView2：

1. 创建隐藏 WebView2 渲染窗口。
2. 注入同一份 HtmlBuilder 输出。
3. 等待 `window.__LABEL_READY__ === true`。
4. 捕获 PNG / RGBA 位图。
5. 交给 BitmapOps 做旋转、镜像、缩放和偏移。
6. 最终通过 Windows GDI 打印。
