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

当前第一版调试画布使用内置固定资产模板 `asset-50x30`，标签尺寸为 `50mm x 30mm`，用于校验网格、外框、可打印区域和组件定位。后续模板编辑器完善后会支持选择任意模板。

当前调试页支持编辑和保存基础校准参数：

- `offsetXmm`
- `offsetYmm`
- `scaleX`
- `scaleY`
- `rotation`
- `mirrorX`
- `mirrorY`

校准参数按 `printerName + paperKey + dpi` 保存到 SQLite 的 `printer_calibrations` 表。调试页生成预览和导出最终 PNG 时会应用当前表单里的校准参数。

点击“打印校准页”会创建一个普通打印任务：

- `printerName` 使用当前表单打印机名称。
- `templateId` 使用内置 `asset-50x30`。
- `debugGrid` 固定为 `true`。
- `paper` 使用 `50mm x 30mm`。
- `rotation`、`mirrorX`、`mirrorY`、`scaleX`、`scaleY`、`offsetXmm`、`offsetYmm` 使用当前表单值。

校准页进入同一套队列、渲染、BitmapOps 和 Windows GDI 打印链路，不走浏览器 `print()`。

当前调试页也支持导出预览 PNG 和最终 PNG。最终 PNG 会写入：

```text
%TEMP%/LabelPrintServer/
```

建议在调整 `offsetXmm`、`offsetYmm`、`scaleX`、`scaleY`、`rotation`、`mirrorX`、`mirrorY` 时同时保存最终 PNG，用于和实际打印结果对照。
