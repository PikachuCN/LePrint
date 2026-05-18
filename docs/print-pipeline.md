# 打印链路文档

核心打印链路固定为：

```text
Template/Data → HTML → WebView2 隐藏渲染 → Bitmap 位图 → 旋转/镜像/缩放/偏移 → Windows GDI / Chromium 打印
```

禁止把前端页面直接 `window.print()` 作为唯一最终打印实现；后端可以受控调用 WebView2/Chromium 打印 API，用于测试不同标签机驱动兼容性。

## 当前阶段

当前版本已经实现模板到 HTML 的基础构建、变量绑定、二维码 SVG 生成，以及 `POST /api/v1/templates/preview` 的 PNG 预览输出。预览 PNG 目前由 Rust 侧离屏 GDI 画布生成，用于先稳定 API 结构、毫米到像素换算和调试网格。

结构化文本组件支持 `autoFit`。HTML 路径会注入浏览器测量脚本，并在字体和自动缩放完成后设置 `window.__LABEL_READY__ = true`；当前 GDI 预览路径也使用相同的最小/最大字号语义做二分测量，避免长资产名称或面单字段直接溢出标签框。

当前 BitmapOps 已支持：

- `rotation`：`0`、`90`、`180`、`270`
- `mirrorX`
- `mirrorY`
- `scaleX`
- `scaleY`
- `placement`
- `offsetXmm`
- `offsetYmm`
- `crop`
- `debugGrid`

模板尺寸和纸张尺寸必须分离。模板负责生成源标签位图，`options.paper` 负责生成最终输出纸张位图。当前 BitmapOps 的处理顺序是：

1. 预览按模板 `size.widthMm / size.heightMm / size.dpi` 渲染源标签位图；真实打印优先按 `options.dpi` 渲染，未指定时读取目标打印机 DPI，最后才回退模板 DPI。这样 203dpi 模板打印到 300dpi 标签机时，会直接生成 300dpi 位图，避免最终 GDI 阶段把 203dpi 位图放大导致文字、二维码和条码边缘变糊。
2. 对源标签位图执行 `crop`、`mirrorX`、`mirrorY`、`rotation`、`scaleX`、`scaleY`。
3. 如果请求包含 `options.paper`，按纸张毫米尺寸和 DPI 创建固定大小的白底纸张位图；如果未传纸张，则按旋转/缩放后的标签外接尺寸自动推导最终纸张。
4. 按 `placement` 选择标签图在纸张位图上的九宫格基准位置，再按 `offsetXmm / offsetYmm` 把处理后的标签图贴放到纸张位图。
5. 在最终位图上绘制 `debugGrid`。
6. 预览、导出最终 PNG 和 GDI 打印都使用这张最终位图。

`options.paper` 表示最终输出纸张，不表示旋转前模板尺寸。例如模板是 `40 x 80mm`，`rotation` 为 `90` 或 `270` 时，推荐纸张是 `80 x 40mm`。显式传入纸张后，校准用的 `scaleX / scaleY` 只改变标签图在这张纸上的占用，不会反过来撑大纸张；若标签或缩放后内容超出纸张边界，超出部分会按纸张画布裁掉，便于真实校准和定位纸张选择错误。未传纸张时，后端才会按旋转和缩放后的标签外接尺寸自动推导纸张。

调试页已接入最终 PNG 导出能力。`POST /api/v1/templates/render/export` 会把当前渲染结果写入软件目录 `Data/temp/`，同时返回 `dataUrl`，便于对比预览图、最终位图和实际打印输出。

## Windows GDI / Chromium 打印

当前版本已实现 GDI 位图打印，并提供实验性的 Chromium 位图打印通道：

1. `POST /print/jobs` 写入内存任务队列并立即返回 `queued`。
2. 后台 worker 进入 `rendering` 状态。
3. 后台 worker 会先读取目标打印机状态。如果 Windows 报告为 `paused`、`offline` 或 `error`，任务直接失败并提示用户恢复队列、检查连接或处理设备错误，不继续向 spooler 提交新作业。
4. 渲染阶段通过全局 `RenderLimiter` 限流，默认同一时间只允许一个标签执行 HTML 构建、位图渲染和 BitmapOps。
5. 渲染完成后释放限流许可。批量任务会先把所有数据都渲染成最终纸张位图并保存调试 PNG，然后进入 `spooling`；GDI 模式用一个 Windows GDI 文档提交整批标签，Chromium 模式按数据顺序逐页提交给 WebView2 打印系统。
6. 进入 GDI 提交前会再次检查打印机状态，避免批量任务中途打印机变成暂停或错误后继续堆积队列。
7. BitmapOps 生成最终纸张位图；随后通过 `OpenPrinterW` 和 `DocumentPropertiesW` 读取驱动默认 `DEVMODE`，再把最终纸张毫米尺寸换算为 Windows `DEVMODE` 使用的 0.1mm，写入 `dmPaperWidth`、`dmPaperLength` 和 `dmOrientation`，并再次交给驱动合并校验。
8. 根据打印机名调用 `CreateDCW`。
9. 使用 `StartDocW` 创建一个打印文档。批量打印时整批数据共用这一个文档；每条数据和每份副本只新增 `StartPage / EndPage` 页面，不再为每张标签单独 `StartDoc / EndDoc`。
10. 对每份副本、每条数据调用 `StartPage`。
11. 打印任务会把实际送入打印机的最终纸张 PNG 保存到软件目录 `Data/temp/print-*.png`，用于对照“预览正常但打印异常”的场景。
12. 若 WebView2 捕获出来的结构化模板位图近似全白，后端会自动改用 Rust GDI 结构化渲染器重新生成源标签位图，避免隐藏 WebView2 打印任务偶发捕获白图。
13. 从打印 DC 读取 `LOGPIXELSX / LOGPIXELSY`，按最终位图的物理毫米尺寸换算目标设备像素。正常情况下，打印渲染 DPI 已经等于目标打印机 DPI，GDI 阶段接近 1:1 提交；若驱动实际 DPI 与接口指定 DPI 不一致，物理尺寸仍保持不变。
14. 若 DPI 换算后的目标设备像素比驱动报告的物理纸张尺寸只多出少量舍入误差，当前阈值为 `4px`，会自动收敛到驱动物理纸张尺寸，避免 `80x40mm @203dpi` 输出到 `300dpi` 标签机时出现 `473px` 高度超过驱动 `472px` 纸张高度这类 1 像素溢出，导致 Windows 队列把作业标记为错误。
15. 在 Rust 侧先用最近邻方式把最终纸张位图缩放到目标设备像素，再把 RGBA 合成到白底并转换为 32 位 BGRA DIBSection。alpha 通道不参与打印，避免驱动把透明或半透明像素解释为空白。
16. 后端使用 `WINSPOOL` 创建设备 DC，把最终纸张位图转换为 32 位 top-down BGRA DIB，再从打印 DC 原点使用 `StretchDIBits` 以 1:1 设备像素写入打印机。打印 DC 的原点通常已经是驱动处理后的可打印区域原点，因此不额外叠加 `PHYSICALOFFSETX / PHYSICALOFFSETY`，避免图像被推到纸外。这里的提交方式参考了同机可正常打印的 `copy` 项目实现。
17. 自定义纸张的 `DEVMODE` 固定使用 `DMORIENT_PORTRAIT`，只声明最终纸张宽高；内容旋转统一由 BitmapOps 完成，避免驱动横向模式再次旋转坐标系而抵消标签旋转。
18. 如果驱动报告的 `PHYSICALWIDTH / PHYSICALHEIGHT` 明显小于目标位图，后端只记录警告并继续绘制，不在 `StartPage` 之后提前返回错误，避免驱动纸张信息不准确时直接输出白纸。
19. 为了兼容会忽略 DIB 位图但能正常绘制 GDI 基础图形的标签机驱动，后端可以把目标设备像素图阈值化为黑白 run，并使用 `MoveToEx / LineTo` 绘制黑色线段。Xprinter XP-D35E 已实测逐 run 的 `PatBlt(BLACKNESS)` 小矩形会出现缺印，因此默认稳定路径必须保留 `LineTo` 双行绘制。打印请求的 `submitMode` 决定实际提交策略：`monochromeOnly` 为默认稳定模式，`bitmapOnly` 只提交 GDI 位图，`compatibility` 为 GDI 位图加黑白线段的诊断混合模式，`chromiumBitmap` 会把最终纸张 PNG 包成自包含 HTML 后交给 WebView2/Chromium 打印系统。Xprinter XP-D35E 已实测仅黑白线段最稳定，位图模式只有第一次稳定、后续容易白纸，混合模式容易乱码并让第二次打印进入错误；Chromium 模式保留为后续兼容性测试通道。
20. Chromium 位图打印不会直接打印原始模板 HTML，而是复用 BitmapOps 之后的最终纸张位图。后端生成白底、零边距、固定毫米纸张尺寸的 HTML，把最终 PNG 作为 `img` 嵌入，等待图片加载后调用 WebView2 `Print`，并设置指定打印机、自定义纸张、零边距、背景打印和 1:1 缩放。
21. 打印前会记录非敏感诊断信息，包括提交模式、源位图像素、源 DPI、目标设备像素、打印机 DPI、可打印区域、物理纸张像素、最终位图近似白度和黑色 run 数，用于区分“渲染白图”和“GDI 提交失败”。调试网格开启时，GDI 位图打印页会额外绘制基础 GDI 诊断边框，用于判断打印 DC 坐标和驱动裁剪是否正常。
22. 页面绘制全部成功后调用 `EndPage` 和 `EndDoc` 完成任务；如果 `StartPage` 后的绘制或提交失败，必须调用 `AbortDoc`，避免把只有几十或一百多字节的空错误任务提交到 Windows 打印队列。
23. GDI 提交阶段使用进程内全局互斥锁串行化，同一时间只允许一个任务进入 `StartDoc` 到 `EndDoc`。`EndDoc` 成功后会等待短暂设备冷却时间，当前为 `5000ms`，因为标签机驱动可能在 Windows spooler 接收作业后仍需要时间完成物理走纸和状态清理；连续快速提交可能让后续作业进入队列错误。
24. 通过 WebSocket 推送 `queued`、`rendering`、`spooling`、`printing`、`completed`、`failed` 或 `cancelled`。

## 队列清理

`POST /api/v1/printers/{printerName}/queue/clear` 会打开指定 Windows 打印机队列，使用 `EnumJobsW` 枚举作业，再逐个调用 `SetJobW(..., JOB_CONTROL_DELETE)` 删除。这个能力用于处理驱动已经进入错误状态、重复测试堆积作业或用户需要快速清空等待队列的场景。

注意：已经从 Windows spooler 进入设备内部缓存的内容可能无法撤回；部分网络打印机、共享打印机或受限权限账户可能拒绝删除作业，接口会返回中文错误而不是静默成功。

## 打印诊断日志

除常规 tracing 日志外，GDI 打印路径会同步写入：

```text
Data/logs/print-diagnostics.log
```

该文件按行记录每次打印的 `jobId`、打印机名称、副本数、纸张尺寸、位图像素、阶段名称和 Windows API 返回信息。重点阶段包括：

- `create_dc_ok` / `create_dc_failed`
- `submit_lock_wait` / `submit_lock_acquired`
- `start_doc_ok` / `start_doc_failed`
- `start_page_ok` / `start_page_failed`
- `draw_bitmap_begin`
- `stretch_dibits_ok` / `stretch_dibits_failed`
- `monochrome_runs_ok`
- `end_page_ok` / `end_page_failed`
- `end_doc_ok` / `end_doc_failed`
- `device_cooldown_begin` / `device_cooldown_done`
- `abort_doc_done`

如果 `end_doc_ok` 已记录，但 Windows 打印队列随后显示“错误”，说明应用已经成功把作业交给 Windows spooler，问题更可能发生在驱动、端口、队列状态或设备侧。此时需要同时查看 Windows 打印队列、打印机驱动日志和软件目录 `Data/temp/` 中保存的打印前 PNG。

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
