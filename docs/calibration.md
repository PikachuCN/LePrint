# 打印校准文档

调试与校准功能用于把预览、最终位图和实际纸张输出对齐。当前调试页已经实现：

- 1mm 网格
- 5mm 加粗网格
- 标签外框
- 可打印区域
- 每台打印机和纸张维度独立保存校准参数
- 导出预览 PNG 和最终打印 PNG
- 组件边框和组件 ID 展示
- 通过当前校准参数提交校准页打印任务

调试页支持选择模板、打印机和纸张。模板尺寸和纸张尺寸是两个独立概念：系统会先按照模板自身 `size` 渲染标签图片，再按照当前打印机纸张创建最终纸张画布，把标签图片经过旋转、镜像、缩放、偏移后贴放到纸张上。调试画布显示的是纸张画布、可打印区域和模板组件边框，用于确认模板在目标纸张上的落点。

纸张推荐只跟随模板旋转后的外接尺寸，不跟随校准缩放。例如模板为 `40 x 80mm`，旋转 `90°` 后推荐纸张是 `80 x 40mm`；如果 `scaleX` 被调整为 `1.02`，纸张仍保持 `80 x 40mm`，只是标签图在纸张内占用约 `81.6 x 40mm`，超出纸张的部分会在最终位图中被裁掉，用于真实校准。

调试页会优先读取 `GET /api/v1/printers/{printerName}/capabilities` 返回的驱动纸张、DPI 和可打印区域；如果驱动能力读取失败或没有纸张数据，则回退到 `50mm x 30mm` 默认纸张。

调试页中的“打印机”和“纸张”必须使用下拉选项：

- 打印机下拉来自 `GET /api/v1/printers`，默认选中系统默认打印机。
- 纸张下拉来自所选打印机的 `capabilities.papers`。
- 纸张标识 `paperKey` 使用纸张 `id`，不再要求人工输入。
- DPI 默认尝试使用打印机能力中的 `dpi.x`，如果不是 `203 / 300 / 600`，则保留当前选择。

模板编辑器的测试数据区域也提供打印机和预览纸张下拉。切换预览纸张不会修改模板尺寸；预览 PNG 和测试打印会使用当前纸张作为输出画布。

当前调试页支持编辑和保存基础校准参数：

- `offsetXmm`
- `offsetYmm`
- `scaleX`
- `scaleY`
- `placement`
- `rotation`
- `mirrorX`
- `mirrorY`

校准参数按 `printerName + paperKey + dpi` 保存到 SQLite 的 `printer_calibrations` 表。调试页切换打印机、纸张或 DPI 后会自动读取对应校准参数；没有保存过时使用默认校准值。调试页生成预览和导出最终 PNG 时会应用当前表单里的校准参数。

当前 BitmapOps 顺序：

1. 按模板尺寸渲染源标签位图。
2. 对源标签位图执行裁剪、镜像、旋转、缩放。
3. 按纸张尺寸创建固定大小的白底最终位图。
4. 按 `placement` 选择标签图在纸张位图上的九宫格基准位置，再按 `offsetXmm`、`offsetYmm` 做毫米级微调。
5. 在最终纸张位图上绘制调试网格。
6. 预览、导出 PNG 和 GDI 打印都使用这张最终纸张位图。

点击“打印校准页”会创建一个普通打印任务：

- `printerName` 使用当前下拉选择的打印机名称。
- `templateId` 使用内置 `asset-50x30`。
- `debugGrid` 跟随页面上的“网格 / 无网格”开关。
- `paper` 使用当前下拉选择的纸张尺寸。
- `rotation`、`mirrorX`、`mirrorY`、`scaleX`、`scaleY`、`placement`、`offsetXmm`、`offsetYmm` 使用当前表单值。

校准页进入同一套队列、渲染、BitmapOps 和 Windows GDI 打印链路，不走浏览器 `print()`。

当前调试页也支持导出预览 PNG 和最终 PNG。最终 PNG 会写入：

```text
%TEMP%/LabelPrintServer/
```

当标签和纸张同尺寸时，`offsetXmm`、`offsetYmm` 会让内容向纸外裁切，肉眼可能只看到边缘变化；当标签小于纸张时，建议先用 `placement` 选择左上、居中、右下等基准位置，再用偏移做细调。

建议在调整 `placement`、`offsetXmm`、`offsetYmm`、`scaleX`、`scaleY`、`rotation`、`mirrorX`、`mirrorY` 时同时保存最终 PNG，用于和实际打印结果对照。
