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

当前第一版调试画布使用内置固定资产模板 `asset-50x30`，组件示例仍来自 `50mm x 30mm` 固定资产标签，但画布纸张尺寸已经改为跟随当前打印机纸张下拉选项。调试页会优先读取 `GET /api/v1/printers/{printerName}/capabilities` 返回的驱动纸张、DPI 和可打印区域；如果驱动能力读取失败或没有纸张数据，则回退到 `50mm x 30mm` 默认纸张。

调试页中的“打印机”和“纸张”必须使用下拉选项：

- 打印机下拉来自 `GET /api/v1/printers`，默认选中系统默认打印机。
- 纸张下拉来自所选打印机的 `capabilities.papers`。
- 纸张标识 `paperKey` 使用纸张 `id`，不再要求人工输入。
- DPI 默认尝试使用打印机能力中的 `dpi.x`，如果不是 `203 / 300 / 600`，则保留当前选择。

模板编辑器的测试数据区域也提供打印机和预览纸张下拉。切换预览纸张会同步更新模板尺寸和 DPI，保存后预览 PNG 与测试打印都会使用同一纸张尺寸。

当前调试页支持编辑和保存基础校准参数：

- `offsetXmm`
- `offsetYmm`
- `scaleX`
- `scaleY`
- `rotation`
- `mirrorX`
- `mirrorY`

校准参数按 `printerName + paperKey + dpi` 保存到 SQLite 的 `printer_calibrations` 表。调试页切换打印机、纸张或 DPI 后会自动读取对应校准参数；没有保存过时使用默认校准值。调试页生成预览和导出最终 PNG 时会应用当前表单里的校准参数。

点击“打印校准页”会创建一个普通打印任务：

- `printerName` 使用当前下拉选择的打印机名称。
- `templateId` 使用内置 `asset-50x30`。
- `debugGrid` 固定为 `true`。
- `paper` 使用当前下拉选择的纸张尺寸。
- `rotation`、`mirrorX`、`mirrorY`、`scaleX`、`scaleY`、`offsetXmm`、`offsetYmm` 使用当前表单值。

校准页进入同一套队列、渲染、BitmapOps 和 Windows GDI 打印链路，不走浏览器 `print()`。

当前调试页也支持导出预览 PNG 和最终 PNG。最终 PNG 会写入：

```text
%TEMP%/LabelPrintServer/
```

建议在调整 `offsetXmm`、`offsetYmm`、`scaleX`、`scaleY`、`rotation`、`mirrorX`、`mirrorY` 时同时保存最终 PNG，用于和实际打印结果对照。
