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
  "printSettings": {
    "printerName": "Xprinter XP-D35E",
    "paperId": "80x40",
    "paperName": "80mm x 40mm",
    "paperWidthMm": 80,
    "paperHeightMm": 40,
    "dpi": 300,
    "scaleX": 1,
    "scaleY": 1,
    "placement": "topLeft",
    "offsetXmm": 0,
    "offsetYmm": 0
  },
  "testData": [
    {
      "assetCode": "FA-2026-0001",
      "assetName": "ThinkPad X1",
      "department": "IT 部门"
    }
  ],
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
| `printSettings` | object | 可选模板默认打印机、纸张和 DPI |
| `testData` | object[] | 可选模板内置测试数据，用于编辑器预览和测试打印 |

毫米到像素换算公式为：

```text
px = mm / 25.4 * dpi
```

## 模板默认打印设置

`printSettings` 用于把模板和常用打印机、纸张、DPI、缩放、偏移和贴放位置绑定起来。编辑器预览、编辑器测试打印、调试校准页和批量打印会默认使用这组设置；第三方通过 `/print/jobs` 只传 `templateId` 且未显式传对应 `options` 字段时，后端也会从模板中补齐。

```json
{
  "printSettings": {
    "printerName": "Xprinter XP-D35E",
    "paperId": "80x40",
    "paperName": "80mm x 40mm",
    "paperWidthMm": 80,
    "paperHeightMm": 40,
    "dpi": 300,
    "scaleX": 1,
    "scaleY": 1,
    "placement": "center",
    "offsetXmm": 0.2,
    "offsetYmm": -0.1
  }
}
```

字段说明：

- `printerName`：模板默认打印机名称。编辑器会自动带入该值；第三方打印请求省略 `printerName` 或传空字符串时，后端也会尝试使用它。
- `paperId` / `paperName`：来源于打印机驱动纸张或应用内推荐纸张，用于编辑器回显和匹配纸张。
- `paperWidthMm` / `paperHeightMm`：最终打印纸张尺寸，必须同时填写且大于 `0mm`。
- `dpi`：默认打印渲染 DPI，仅允许 `203`、`300`、`600`。建议跟目标打印机 DPI 一致，例如 300dpi 标签机使用 `300`。
- `scaleX` / `scaleY`：标签图贴到纸张画布前的缩放比例，必须大于 `0`。
- `placement`：标签图在最终纸张画布中的基准位置，支持九宫格位置，例如 `topLeft`、`center`、`bottomRight`。
- `offsetXmm` / `offsetYmm`：在 `placement` 基准位置上继续微调的毫米偏移。

显式请求参数优先级高于模板默认值：`/print/jobs` 中传入的 `options.paper`、`options.dpi`、`options.scaleX`、`options.scaleY`、`options.placement`、`options.offsetXmm` 和 `options.offsetYmm` 会覆盖 `printSettings` 中的同名语义。没有显式传入时，后端才按模板默认设置补齐；纸张仍缺省时才按模板旋转和缩放后的外接尺寸推导，并尝试读取打印机 DPI。

## 模板测试数据

`testData` 用于把常用调试参数保存在模板内。模板编辑器打开模板时会自动加载该字段，预览使用第一条数据，测试打印会把数组内所有对象作为批量数据提交。

```json
{
  "testData": [
    {
      "assetCode": "FA-2026-0001",
      "assetName": "ThinkPad X1",
      "department": "IT 部门"
    },
    {
      "assetCode": "FA-2026-0002",
      "assetName": "显示器",
      "department": "行政部"
    }
  ]
}
```

约束：

- `testData` 只能是 JSON 对象数组；旧模板缺省该字段时按空数组兼容。
- 编辑器允许先输入半成品 JSON，但只有格式合法时才会写回模板并随保存落库。
- 单个 JSON 对象输入会在编辑器中自动按一条测试数据处理，保存时写入数组。

## 参数类型

`params[].type` 支持：

- `string`
- `number`
- `date`
- `boolean`
- `object`
- `array`

## 当前支持的组件

当前 Rust Schema 已支持 `text`、`qrcode`、`barcode`、`rect`。`table` 已完成下一阶段设计，尚未接入运行时 schema；图片、线条和 HTML 片段会在后续继续补充。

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
    "fontFamily": "Microsoft YaHei",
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

`fontFamily` 用于指定文本组件字体，例如 `Microsoft YaHei`、`SimSun`、`SimHei`、`KaiTi`、`FangSong`、`Arial`、`Consolas`。当前 GDI 预览路径和结构化 HTML 路径都已接入字体和自动缩放。HTML 路径会等待字体加载完成后设置 `window.__LABEL_READY__ = true`，后续 WebView2 捕获可以复用同一套就绪信号。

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

### table 设计

`table` 是下一阶段计划组件，本轮只定义设计，不接入运行时 schema。第一版表格只做标签内的“有限行表格”，用于快递明细、资产配件列表、盘点清单等短列表；它不是分页报表引擎。

推荐组件结构如下：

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
  "maxRows": 3,
  "emptyText": "无明细",
  "overflow": "clip",
  "header": {
    "visible": true,
    "heightMm": 4,
    "background": "#f2f3f5",
    "style": {
      "fontSizePt": 7,
      "bold": true,
      "align": "center",
      "verticalAlign": "middle"
    }
  },
  "columns": [
    {
      "id": "name",
      "title": "名称",
      "binding": "name",
      "widthMm": 24,
      "style": {
        "align": "left"
      }
    },
    {
      "id": "qty",
      "title": "数量",
      "binding": "qty",
      "widthMm": 10,
      "style": {
        "align": "right"
      }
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

#### table 字段

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `binding` | string | 指向数据对象里的数组字段，例如 `items`、`packages`、`order.lines` |
| `rowHeightMm` | number | 数据行高度，单位毫米，必须大于 `0` |
| `maxRows` | number | 可选，最多渲染的数据行数量；未设置时按组件高度自动计算 |
| `emptyText` | string | 数据为空或绑定结果不是数组时显示的占位文本 |
| `overflow` | `clip` \| `shrink` | 超出可容纳行数时的处理策略；第一版默认 `clip` |
| `header` | object | 表头配置 |
| `columns` | array | 列定义，至少 1 列 |
| `style` | object | 表格外框、网格线和默认单元格样式 |

默认值建议：

- `rowHeightMm`：`4`
- `maxRows`：不设置，由组件高度自动计算
- `emptyText`：`无数据`
- `overflow`：`clip`
- `header.visible`：`true`
- `header.heightMm`：沿用 `rowHeightMm`
- `style.border.widthPx`：`0`
- `style.grid.widthPx`：`1`
- `style.cellPaddingMm`：`0.6`

#### header 字段

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `visible` | boolean | 是否显示表头，默认 `true` |
| `heightMm` | number | 表头高度，默认等于 `rowHeightMm` |
| `background` | string | 表头背景色 |
| `style` | object | 表头文字样式，字段沿用文本组件的字体、粗体、对齐、垂直对齐、颜色 |

#### columns 字段

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `id` | string | 列唯一标识，不能为空 |
| `title` | string | 表头标题，支持 `{{变量}}`，变量上下文为根数据对象 |
| `binding` | string | 单元格字段绑定，默认相对当前行对象解析 |
| `text` | string | 单元格模板文本；未设置 `binding` 时使用，支持 `{{变量}}` |
| `widthMm` | number | 列宽，单位毫米；所有列宽总和应小于或等于表格宽度 |
| `style` | object | 当前列数据单元格样式，字段沿用文本组件样式的安全子集 |

列样式第一版支持：

- `fontSizePt`
- `minFontSizePt`
- `maxFontSizePt`
- `autoFit`
- `bold`
- `italic`
- `multiline`
- `lineHeight`
- `align`
- `verticalAlign`
- `color`
- `background`

#### style 字段

```json
{
  "border": {
    "widthPx": 1,
    "color": "#000",
    "style": "solid"
  },
  "grid": {
    "widthPx": 1,
    "color": "#000",
    "style": "solid"
  },
  "cellPaddingMm": 0.8,
  "background": "#ffffff",
  "cellStyle": {
    "fontSizePt": 7,
    "align": "left",
    "verticalAlign": "middle",
    "multiline": false,
    "autoFit": true
  }
}
```

`border` 表示表格外框；`grid` 表示内部横线和竖线；`cellPaddingMm` 同时作用于左右和上下内边距。`cellStyle` 是所有数据单元格的默认样式，列级 `style` 可以覆盖它。

#### table 校验规则

表格接入运行时 schema 后，保存模板时必须校验：

- `binding` 不能为空，只允许点路径语法，例如 `items`、`order.lines`。
- `rowHeightMm` 必须大于 `0`，且不能大于表格组件高度。
- `maxRows` 如果存在，必须是大于 `0` 的整数。
- `header.heightMm` 必须大于或等于 `0`；显示表头时，`header.heightMm + rowHeightMm` 不能超过表格高度。
- `columns` 至少包含 1 列，列 `id` 在当前表格内唯一。
- 每列 `widthMm` 必须大于 `0`；第一版不支持自动列宽。
- 所有列宽总和不能大于表格 `widthMm`。允许小于表格宽度，剩余空间留白，不自动拉伸列宽。
- `overflow` 第一版只允许 `clip`；如果提交 `shrink`，可以返回 `INVALID_TEMPLATE` 或显式降级为 `clip`，但必须在 API 响应或日志中可诊断。
- 单元格 `text` 和 `binding` 同时存在时，优先使用 `text`，因为它能表达组合字段，例如 `{{name}} x {{qty}}`。
- 表格坐标和尺寸仍遵守通用组件规则，不能超出标签范围。

运行期数据校验建议：

- `table.binding` 解析不到字段、字段为 `null` 或不是数组时，不让整个模板失败，显示 `emptyText`。
- 数组元素不是对象时，仍允许把当前元素作为 `value` 绑定，例如列 `binding: "value"`。
- 单元格取值为对象或数组时，默认转成紧凑 JSON 字符串；后续可增加格式化器。
- 超出行数的数据只裁剪显示，不影响批量打印任务继续处理下一张标签。

#### 数据绑定规则

表格的数据绑定分三层：

1. `table.binding` 从根数据对象中解析数组，例如 `items`。
2. `columns[].binding` 默认从当前行对象中解析，例如 `name`、`qty`、`receiver.name`。
3. `columns[].text` 支持模板文本，例如 `第{{index}}行 {{name}}`。

特殊变量：

- `index`：当前行序号，从 `1` 开始。
- `index0`：当前行序号，从 `0` 开始。
- `$`：根数据对象。列绑定写 `$.assetCode` 时从根对象取值，而不是从当前行取值。

示例数据：

```json
{
  "assetCode": "FA-2026-0001",
  "items": [
    {
      "name": "主机",
      "qty": 1
    },
    {
      "name": "电源适配器",
      "qty": 1
    }
  ]
}
```

#### 渲染规则

第一版表格渲染必须进入统一链路：`table JSON + data → HTML table/div → WebView2 → BitmapOps → GDI`。

HTML 结构建议使用 `div` 网格而不是原生 `<table>`，便于用毫米尺寸稳定控制列宽、行高和边框：

```html
<div class="cmp table" style="left:2mm;top:10mm;width:46mm;height:16mm;">
  <div class="table-row table-header" style="height:4mm;">
    <div class="table-cell" style="width:24mm;">名称</div>
    <div class="table-cell" style="width:10mm;">数量</div>
  </div>
  <div class="table-row" style="height:4mm;">
    <div class="table-cell">主机</div>
    <div class="table-cell">1</div>
  </div>
</div>
```

渲染必须遵守：

- 表格组件本身使用绝对定位和毫米坐标。
- 列宽按 `widthMm` 转像素；未明确列宽的列第一版不支持。
- 行高按 `rowHeightMm` 转像素。
- 表头占用高度后，剩余高度用于数据行。
- `maxRows` 和剩余高度共同决定实际渲染行数。
- `overflow: "clip"` 时超出行直接不渲染，并在调试日志记录非敏感摘要。
- `overflow: "shrink"` 是预留策略，第一版可以先拒绝或降级为 `clip`，不要静默改变字号造成扫码/文字不可控。
- 单元格文本复用文本组件的变量插值、行内标记、安全转义和自动缩放逻辑。
- 表格不得加载外部资源，不允许单元格 HTML 片段执行脚本。

#### 编辑器交互设计

模板编辑器下一阶段接入 `table` 时，建议提供：

- 左侧组件面板新增“表格”按钮。
- 画布中表格显示真实表头、前几行测试数据和网格线。
- 表格组件默认尺寸建议为标签宽度的 `80%`、高度 `16mm`；如果标签高度不足，按剩余空间自动压缩到可放置范围。
- 属性面板新增“表格”分组：绑定数组、行高、最大行数、空数据文本、溢出策略、外框、网格线、单元格内边距。
- 属性面板新增“列”分组：列列表、添加列、删除列、上移、下移、列宽、标题、绑定字段、模板文本、对齐和字体。
- 列列表需要显示当前列宽总和和表格宽度；超宽时在保存前给出中文错误。
- 拖动列边界时以 `0.5mm` 为最小步进，按住 `Shift` 时吸附到 `1mm`。
- 测试数据弹层默认示例补充 `items` 数组，便于立即预览。
- 保存时仍由后端 schema 校验最终模板。

默认新增表格建议：

```json
{
  "id": "table_时间戳",
  "type": "table",
  "xMm": 2,
  "yMm": 10,
  "widthMm": 46,
  "heightMm": 16,
  "binding": "items",
  "rowHeightMm": 4,
  "emptyText": "无数据",
  "overflow": "clip",
  "header": {
    "visible": true,
    "heightMm": 4
  },
  "columns": [
    {
      "id": "name",
      "title": "名称",
      "binding": "name",
      "widthMm": 28
    },
    {
      "id": "qty",
      "title": "数量",
      "binding": "qty",
      "widthMm": 14
    }
  ],
  "style": {
    "border": {
      "widthPx": 1,
      "color": "#000",
      "style": "solid"
    },
    "grid": {
      "widthPx": 1,
      "color": "#000",
      "style": "solid"
    },
    "cellPaddingMm": 0.6
  }
}
```

#### API 和 OpenAPI 暴露策略

在表格运行时完全接入前：

- `docs/template-schema.md` 可以保留 `table` 设计。
- `docs/api.md` 必须明确 `table` 不能提交到当前模板 CRUD 或打印接口。
- OpenAPI 的 `LabelComponent.type.enum` 不应包含 `table`，避免第三方系统误判为当前版本可用。

正式接入表格后，再同步修改：

- Rust serde schema 和 validator。
- TypeScript 类型与模板编辑器。
- OpenAPI `LabelComponent.type.enum`。
- `docs/api.md` 的模板示例、预览示例和错误码说明。
- Demo 测试数据和接入说明。

#### 后端实现步骤

下一阶段实现建议按以下顺序拆提交：

1. 扩展 Rust `LabelComponent::Table`、`TableComponent`、`TableColumn`、`TableStyle`、`TableHeader` schema。
2. 扩展 TypeScript 模板类型和编辑器 `ComponentType`。
3. 在 validator 中校验表格宽高、行高、列数量、列宽总和、绑定字段和溢出策略。
4. 在 `HtmlBuilder` 中实现表格 HTML 生成，并复用文本单元格样式函数。
5. 在 GDI 结构化兜底渲染中绘制表格外框、网格线和纯文本单元格。
6. 在模板编辑器中新增表格组件、属性面板和画布真实预览。
7. 在 `docs/api.md`、OpenAPI 和 Demo 数据中补充表格示例。

#### 验收场景

- 模板中加入 `items` 表格，测试数据包含 2 行时，预览和打印都显示 2 行。
- 数据为空数组时显示 `emptyText`。
- 数据超过可容纳行数时，第一版只显示可容纳行，不挤压表格高度。
- 列宽总和超过表格宽度时保存失败，返回 `INVALID_TEMPLATE`。
- 单元格写 `{{$.assetCode}}-{{index}}-{{name}}` 时能正确取根对象、行号和当前行字段。
- 表格外框和内部网格线在预览 PNG 与打印结果中一致。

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
  "printSettings": {
    "printerName": "Xprinter XP-D35E",
    "paperId": "80x40",
    "paperName": "80mm x 40mm",
    "paperWidthMm": 80,
    "paperHeightMm": 40,
    "dpi": 300
  },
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
- `printSettings.dpi` 仅允许 `203`、`300`、`600`。
- `printSettings.paperWidthMm` 和 `printSettings.paperHeightMm` 必须同时填写且大于 `0mm`。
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
  "app": "LePrint",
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
