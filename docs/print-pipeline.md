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

模板尺寸和纸张尺寸必须分离。模板负责生成源标签位图，`options.paper` 负责生成最终输出纸张位图。当前 BitmapOps 的处理顺序是：

1. 按模板 `size.widthMm / size.heightMm / size.dpi` 渲染源标签位图。
2. 对源标签位图执行 `crop`、`mirrorX`、`mirrorY`、`rotation`、`scaleX`、`scaleY`。
3. 如果请求包含 `options.paper`，按纸张毫米尺寸和 DPI 创建固定大小的白底纸张位图；如果未传纸张，则按旋转/缩放后的标签外接尺寸自动推导最终纸张。
4. 按 `offsetXmm / offsetYmm` 把处理后的标签图贴放到纸张位图。
5. 在最终位图上绘制 `debugGrid`。
6. 预览、导出最终 PNG 和 GDI 打印都使用这张最终位图。

`options.paper` 表示最终输出纸张，不表示旋转前模板尺寸。例如模板是 `40 x 80mm`，`rotation` 为 `90` 或 `270` 时，推荐纸张是 `80 x 40mm`。显式传入纸张后，校准用的 `scaleX / scaleY` 只改变标签图在这张纸上的占用，不会反过来撑大纸张；若标签或缩放后内容超出纸张边界，超出部分会按纸张画布裁掉，便于真实校准和定位纸张选择错误。未传纸张时，后端才会按旋转和缩放后的标签外接尺寸自动推导纸张。

调试页已接入最终 PNG 导出能力。`POST /api/v1/templates/render/export` 会把当前渲染结果写入 `%TEMP%/LabelPrintServer/`，同时返回 `dataUrl`，便于对比预览图、最终位图和实际打印输出。

## Windows GDI 打印

当前版本已实现第一版 GDI 位图打印：

1. `POST /print/jobs` 写入内存任务队列并立即返回 `queued`。
2. 后台 worker 进入 `rendering` 状态。
3. 渲染阶段通过全局 `RenderLimiter` 限流，默认同一时间只允许一个标签执行 HTML 构建、位图渲染和 BitmapOps。
4. 渲染完成后释放限流许可，随后进入 `spooling`。
5. BitmapOps 生成最终纸张位图；随后通过 `OpenPrinterW` 和 `DocumentPropertiesW` 读取驱动默认 `DEVMODE`，再把最终纸张毫米尺寸换算为 Windows `DEVMODE` 使用的 0.1mm，写入 `dmPaperWidth`、`dmPaperLength` 和 `dmOrientation`，并再次交给驱动合并校验。
6. 根据打印机名调用 `CreateDCW`。
7. 使用 `StartDocW` 创建打印文档。
8. 对每份副本调用 `StartPage`。
9. 打印任务会把实际送入打印机的最终纸张 PNG 保存到 `%TEMP%/LabelPrintServer/print-*.png`，用于对照“预览正常但打印异常”的场景。
10. 若 WebView2 捕获出来的结构化模板位图近似全白，后端会自动改用 Rust GDI 结构化渲染器重新生成源标签位图，避免隐藏 WebView2 打印任务偶发捕获白图。
11. 从打印 DC 读取 `LOGPIXELSX / LOGPIXELSY`，按最终位图的物理毫米尺寸换算目标设备像素。模板 DPI 和打印机 DPI 不一致时，物理尺寸仍保持不变。
12. 在 Rust 侧先用最近邻方式把最终纸张位图缩放到目标设备像素，再把 RGBA 合成到白底并转换为 32 位 BGRA DIBSection。alpha 通道不参与打印，避免驱动把透明或半透明像素解释为空白。
13. 后端使用 `WINSPOOL` 创建设备 DC，把最终纸张位图转换为 32 位 top-down BGRA DIB，再从打印 DC 原点使用 `StretchDIBits` 以 1:1 设备像素写入打印机。打印 DC 的原点通常已经是驱动处理后的可打印区域原点，因此不额外叠加 `PHYSICALOFFSETX / PHYSICALOFFSETY`，避免图像被推到纸外。这里的提交方式参考了同机可正常打印的 `copy` 项目实现。
14. 自定义纸张的 `DEVMODE` 固定使用 `DMORIENT_PORTRAIT`，只声明最终纸张宽高；内容旋转统一由 BitmapOps 完成，避免驱动横向模式再次旋转坐标系而抵消标签旋转。
15. 如果驱动报告的 `PHYSICALWIDTH / PHYSICALHEIGHT` 小于目标位图，后端只记录警告并继续绘制，不在 `StartPage` 之后提前返回错误，避免驱动纸张信息不准确时直接输出白纸。
16. 为了兼容会忽略 DIB 位图但能正常绘制 GDI 基础图形的标签机驱动，后端会把目标设备像素图阈值化为黑白 run，并使用 `MoveToEx / LineTo` 叠加绘制黑色线段。这个兜底路径和 GDI 自检页使用同类基础图元，牺牲灰度，但适合标签、二维码、条码和文字。
17. 打印前会记录非敏感诊断信息，包括源位图像素、源 DPI、目标设备像素、打印机 DPI、可打印区域、物理纸张像素、最终位图近似白度和黑色 run 数，用于区分“渲染白图”和“GDI 提交失败”。调试网格开启时，GDI 位图打印页会额外绘制基础 GDI 诊断边框，用于判断打印 DC 坐标和驱动裁剪是否正常。
18. 页面绘制全部成功后调用 `EndPage` 和 `EndDoc` 完成任务；如果 `StartPage` 后的绘制或提交失败，必须调用 `AbortDoc`，避免把只有几十或一百多字节的空错误任务提交到 Windows 打印队列。
19. 通过 WebSocket 推送 `queued`、`rendering`、`spooling`、`printing`、`completed`、`failed` 或 `cancelled`。

渲染限流只覆盖 HTML/位图阶段，不覆盖 GDI 提交阶段。这样后续切换为隐藏 WebView2 捕获时，可以避免多个隐藏 WebView 同时抢占资源；已经生成位图的任务仍可以继续交给 Windows spooler。

当前限制：

- 自定义纸张已经通过本次打印的 `DEVMODE` 设置，但不同打印机驱动可能拒绝或忽略该尺寸。
- 队列进度按每张标签的渲染和提交情况估算，不代表驱动真实百分比。
- 当前渲染并发数先固定为 1，后续可在配置页开放为高级参数。
- 已经提交给 Windows spooler 的单页 GDI 任务仍不能保证立刻取消。
- HTML 模板打印仍等待隐藏 WebView2 捕获里程碑补齐真实渲染。

后续 Milestone 10 会把最终预览和打印前位图捕获切换为隐藏 WebView2：

1. 创建隐藏 WebView2 渲染窗口。
2. 注入同一份 HtmlBuilder 输出。
3. 等待 `window.__LABEL_READY__ === true`。
4. 捕获 PNG / RGBA 位图。
5. 交给 BitmapOps 做旋转、镜像、缩放、偏移并贴放到纸张画布。
6. 最终通过 Windows GDI 打印。
