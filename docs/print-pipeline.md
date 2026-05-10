# 打印链路文档

核心打印链路固定为：

```text
Template/Data → HTML → WebView2 隐藏渲染 → Bitmap 位图 → 旋转/镜像/缩放/偏移 → Windows GDI 打印
```

禁止使用浏览器 `print()` 作为最终打印实现。
