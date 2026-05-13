# 模板结构文档

模板支持 `structured` 和 `html` 两种模式。两种模式最终都会进入统一链路：模板和数据合并为 HTML，再通过 WebView2 渲染为位图，经过 BitmapOps 后交给 Windows GDI 打印。

## 基础结构

```json
{
  "id": "asset-50x30",
  "name": "固定资产标签 50x30",
  "mode": "structured",
  "version": 1,
  "size": {
    "widthMm": 50,
    "heightMm": 30,
    "dpi": 203
  },
  "layout": {
    "rotation": 0,
    "mirrorX": false,
    "mirrorY": false
  },
  "params": [
    {
      "name": "assetCode",
      "type": "string",
      "required": true
    }
  ],
  "components": [],
  "createdAt": "2026-05-10T12:00:00+08:00",
  "updatedAt": "2026-05-10T12:00:00+08:00"
}
```

## 字段约束

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `id` | string | 模板唯一标识，不能为空 |
| `name` | string | 模板名称，不能为空 |
| `mode` | `structured` 或 `html` | 模板模式 |
| `version` | number | 模板版本 |
| `size.widthMm` | number | 标签宽度，单位毫米 |
| `size.heightMm` | number | 标签高度，单位毫米 |
| `size.dpi` | `203`、`300`、`600` | 目标打印 DPI |
| `layout.rotation` | `0`、`90`、`180`、`270` | 打印旋转角度 |
| `layout.mirrorX` | boolean | 是否水平镜像 |
| `layout.mirrorY` | boolean | 是否垂直镜像 |
| `params` | array | 模板变量声明 |
| `components` | array | 结构化组件列表 |
| `html` | object | HTML 模板内容，仅 `html` 模式必填 |

毫米到像素换算公式为：

```text
px = mm / 25.4 * dpi
```

## 参数类型

`params[].type` 支持：

- `string`
- `number`
- `date`
- `boolean`
- `object`
- `array`

## 当前支持的组件

当前 Rust Schema 已支持 `text`、`qrcode`、`barcode`、`rect`，后续会继续补充图片、线条和 HTML 片段。

所有结构化组件都支持以下通用字段：

- `id`：组件唯一标识。
- `xMm`、`yMm`、`widthMm`、`heightMm`：毫米坐标和尺寸。
- `name`：可选显示名称。
- `rotate`：组件旋转角度。
- `visible`：是否参与预览和打印。
- `zIndex`：编辑器层级标记。
- `locked`：编辑器锁定状态；渲染和打印会忽略该字段。

### 通用样式约定

`border` 在文本、矩形、二维码和条形码样式中使用同一结构：

```json
{
  "widthPx": 1,
  "color": "#000",
  "style": "solid"
}
```

`widthPx` 默认 `0`，表示不绘制边框；`color` 默认 `#000`；`style` 默认 `solid`，可选 `solid`、`dashed`、`dotted`。旧模板中只保存了 `widthPx` 的边框对象会自动补齐黑色实线。

### text

```json
{
  "id": "assetName",
  "type": "text",
  "xMm": 2,
  "yMm": 8,
  "widthMm": 32,
  "heightMm": 6,
  "binding": "assetName",
  "style": {
    "fontSizePt": 10,
    "autoFit": true,
    "bold": true
  }
}
```

文本组件支持 `autoFit` 自动缩小字体。启用后，渲染器会在 `minFontSizePt` 到 `maxFontSizePt` 之间做二分测量，尽量让文本完整落在组件框内：

```json
{
  "id": "assetName",
  "type": "text",
  "xMm": 2,
  "yMm": 8,
  "widthMm": 32,
  "heightMm": 6,
  "binding": "assetName",
  "style": {
    "fontSizePt": 10,
    "minFontSizePt": 6,
    "maxFontSizePt": 10,
    "autoFit": true
  }
}
```

当前 GDI 预览路径和结构化 HTML 路径都已接入自动缩放。HTML 路径会等待字体加载完成后设置 `window.__LABEL_READY__ = true`，后续 WebView2 捕获可以复用同一套就绪信号。

`text` 字段也支持变量插值，因此可以写组合文案，而不是只能选择固定文本或单个绑定字段：

```json
{
  "id": "owner",
  "type": "text",
  "xMm": 2,
  "yMm": 21,
  "widthMm": 32,
  "heightMm": 5,
  "text": "使用人:{{assetName}}",
  "style": {
    "fontSizePt": 8
  }
}
```

如果同时填写 `binding` 和 `text`，渲染器会优先使用 `binding` 对应的值；只有未填写 `binding` 时才会对 `text` 做 `{{变量}}` 插值。

`text` 字段支持轻量行内标记，变量插值会先执行，再解析标记：

| 标记 | 效果 | 示例 |
| --- | --- | --- |
| `++文字++` | 下划线 | `使用人:++{{assetName}}++` |
| `~~文字~~` | 删除线 | `~~旧编号~~` |
| `^文字^` | 上标 | `m^2^` |
| `~文字~` | 下标 | `H~2~O` |

标记不支持嵌套，未闭合时按普通文本处理；需要输出标记本身时可以使用反斜杠转义，例如 `\++文本\++`。

### qrcode

```json
{
  "id": "qr",
  "type": "qrcode",
  "xMm": 36,
  "yMm": 5,
  "widthMm": 12,
  "heightMm": 12,
  "binding": "assetCode",
  "errorCorrection": "M",
  "style": {
    "background": "#ffffff",
    "border": {
      "widthPx": 1,
      "color": "#000",
      "style": "solid"
    }
  }
}
```

`value` 支持变量插值，例如 `"value": "资产:{{assetCode}}"`。如果同时填写 `binding` 和 `value`，优先使用 `binding`。

二维码组件支持 `style.background` 和 `style.border`。码图本身仍按白底黑码生成，以保证扫码稳定；背景和边框用于组件外框。

### barcode

```json
{
  "id": "waybillNo",
  "type": "barcode",
  "xMm": 2,
  "yMm": 22,
  "widthMm": 46,
  "heightMm": 6,
  "binding": "waybillNo",
  "format": "CODE128",
  "showText": true,
  "style": {
    "background": "#ffffff",
    "border": {
      "widthPx": 1,
      "color": "#000",
      "style": "solid"
    }
  }
}
```

`value` 支持变量插值，例如 `"value": "单号:{{waybillNo}}"`。条码组件仍要求最终替换后的文本能被所选条码格式编码。

`format` 当前支持：

- `CODE128`
- `EAN13`
- `CODE39`
- `ITF`
- `UPC`

当前 `CODE128` 使用字符集 B，适合资产编号、面单号等可打印 ASCII 内容。EAN13、ITF 和 UPC 会按数字内容校验，后续会继续补齐更多条码格式细节和前端编辑约束。

条形码组件支持 `style.background` 和 `style.border`。边框不会改变条码编码内容，但会占用组件内部空间，建议为条码保留足够高度。

### rect

```json
{
  "id": "border",
  "type": "rect",
  "xMm": 0.5,
  "yMm": 0.5,
  "widthMm": 49,
  "heightMm": 29,
  "style": {
    "border": {
      "widthPx": 1,
      "color": "#000"
    }
  }
}
```

### table 设计草案

`table` 是下一阶段计划组件，本轮只定义设计，不接入运行时 schema。第一版推荐用于绑定数组行数据：

```json
{
  "id": "itemsTable",
  "type": "table",
  "xMm": 2,
  "yMm": 10,
  "widthMm": 46,
  "heightMm": 16,
  "binding": "items",
  "rowHeightMm": 4,
  "header": {
    "visible": true,
    "heightMm": 4
  },
  "columns": [
    {
      "id": "name",
      "title": "名称",
      "binding": "name",
      "widthMm": 24
    },
    {
      "id": "qty",
      "title": "数量",
      "binding": "qty",
      "widthMm": 10
    }
  ],
  "style": {
    "border": {
      "widthPx": 1,
      "color": "#000",
      "style": "solid"
    }
  }
}
```

`binding` 指向数据对象里的数组字段，例如 `items`。列绑定以当前行对象为上下文；需要引用根对象时使用 `$.assetCode`，行号使用 `index`。第一版表格只渲染组件高度内能容纳的行，不自动分页；批量打印仍由打印任务数据数组负责。

## 校验规则

## HTML 模板

`mode` 为 `html` 时，模板必须提供 `html.content`，`html.css` 可选。HTML 模板同样使用 `size.widthMm`、`size.heightMm` 和 `size.dpi` 决定渲染视口，推荐在样式里使用 `width:100%;height:100%;` 让内容填满标签画布。

```json
{
  "id": "waybill-html-80x40",
  "name": "HTML 快递单 80x40",
  "mode": "html",
  "version": 1,
  "size": {
    "widthMm": 80,
    "heightMm": 40,
    "dpi": 203
  },
  "layout": {
    "rotation": 0,
    "mirrorX": false,
    "mirrorY": false
  },
  "params": [],
  "components": [],
  "html": {
    "content": "<div class=\"label\"><div class=\"title\">{{receiver.name}}</div><div>{{waybillNo}}</div></div>",
    "css": ".label{width:100%;height:100%;padding:4mm;font-family:\"Microsoft YaHei\"}.title{font-size:14pt;font-weight:700;}"
  },
  "createdAt": "2026-05-10T12:00:00+08:00",
  "updatedAt": "2026-05-10T12:00:00+08:00"
}
```

HTML 和 CSS 都支持 `{{field}}`、`{{receiver.name}}` 变量插值。服务端会移除 `<script>` 和 `javascript:` 这类高风险内容；第一版不允许依赖外部网络资源作为稳定打印内容。

- 模板 `id` 和 `name` 不能为空。
- 宽高必须大于 `0mm`。
- DPI 仅允许 `203`、`300`、`600`。
- `html` 模式必须提供 `html.content`。
- 组件 `id` 不能为空。
- 组件宽高必须大于 `0mm`。
- 组件坐标不能为负数。
- 组件不能超出标签范围。
- 文本 `autoFit` 不会放大超过 `maxFontSizePt`，默认最大值为 `fontSizePt`。

## 导入导出格式

模板管理页和 API 会使用模板包导出多个模板：

```json
{
  "app": "label-print-server",
  "schemaVersion": 1,
  "exportedAt": "2026-05-10T16:00:00+08:00",
  "templates": []
}
```

导入接口兼容以下三种 JSON：

- 上述模板包。
- 模板数组。
- 单个模板对象。

服务端会逐个执行相同的 Schema 校验。导入模板包时可以提供 `overwrite: false`，用于在同 ID 模板已经存在时跳过导入。
