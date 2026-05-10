# 打印链路文档

核心打印链路固定为：

```text
Template/Data → HTML → WebView2 隐藏渲染 → Bitmap 位图 → 旋转/镜像/缩放/偏移 → Windows GDI 打印
```

禁止使用浏览器 `print()` 作为最终打印实现。

## 当前阶段

当前版本已经实现模板到 HTML 的基础构建、变量绑定、二维码 SVG 生成，以及 `POST /api/v1/templates/preview` 的 PNG 预览输出。预览 PNG 目前由 Rust 侧离屏 GDI 画布生成，用于先稳定 API 结构、毫米到像素换算和调试网格。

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

后续 Milestone 10 会把最终预览和打印前位图捕获切换为隐藏 WebView2：

1. 创建隐藏 WebView2 渲染窗口。
2. 注入同一份 HtmlBuilder 输出。
3. 等待 `window.__LABEL_READY__ === true`。
4. 捕获 PNG / RGBA 位图。
5. 交给 BitmapOps 做旋转、镜像、缩放和偏移。
6. 最终通过 Windows GDI 打印。
