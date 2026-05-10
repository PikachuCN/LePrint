# 打印校准文档

调试与校准功能会在后续里程碑实现，目标能力包括：

- 1mm 网格
- 5mm 加粗网格
- 标签外框
- 可打印区域
- 每台打印机和纸张维度独立保存校准参数
- 导出预览 PNG 和最终打印 PNG

当前调试页已经支持编辑和保存基础校准参数：

- `offsetXmm`
- `offsetYmm`
- `scaleX`
- `scaleY`
- `rotation`
- `mirrorX`
- `mirrorY`

校准参数按 `printerName + paperKey + dpi` 保存到 SQLite 的 `printer_calibrations` 表。调试页生成预览和导出最终 PNG 时会应用当前表单里的校准参数。

当前调试页也支持导出预览 PNG 和最终 PNG。最终 PNG 会写入：

```text
%TEMP%/LabelPrintServer/
```

建议在调整 `offsetXmm`、`offsetYmm`、`scaleX`、`scaleY`、`rotation`、`mirrorX`、`mirrorY` 时同时保存最终 PNG，用于和实际打印结果对照。
