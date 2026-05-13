use qrcodegen::{QrCode, QrCodeEcc};
use serde_json::Value;

use crate::template::{
    schema::{BorderStyle, ComponentBase, LabelComponent, LabelTemplate, TemplateMode},
    variable,
};

use super::{barcode, bitmap_ops::mm_to_px};

pub fn build_label_html(
    template: &LabelTemplate,
    data: &Value,
    debug_grid: bool,
) -> Result<String, String> {
    match template.mode {
        TemplateMode::Structured => build_structured_html(template, data, debug_grid),
        TemplateMode::Html => build_custom_html(template, data),
    }
}

fn build_structured_html(
    template: &LabelTemplate,
    data: &Value,
    debug_grid: bool,
) -> Result<String, String> {
    let mut html = String::new();
    html.push_str("<!doctype html><html><head><meta charset=\"utf-8\" />");
    html.push_str("<style>");
    html.push_str(css_reset());
    let width_px = mm_to_px(template.size.width_mm, template.size.dpi);
    let height_px = mm_to_px(template.size.height_mm, template.size.dpi);
    html.push_str(&format!(
        ".label-page{{position:relative;overflow:hidden;background:#fff;width:{width_px}px;height:{height_px}px;}}",
    ));
    if debug_grid {
        let ten_mm_px = mm_to_px(10.0, template.size.dpi);
        html.push_str(&format!(".label-page{{background-image:linear-gradient(to right,rgba(29,33,41,.24) 1px,transparent 1px),linear-gradient(to bottom,rgba(29,33,41,.24) 1px,transparent 1px);background-size:{ten_mm_px}px {ten_mm_px}px,{ten_mm_px}px {ten_mm_px}px;}}"));
    }
    html.push_str("</style></head><body>");
    html.push_str("<div class=\"label-page\">");

    for component in &template.components {
        html.push_str(&component_html(component, data, template.size.dpi)?);
    }

    html.push_str("</div>");
    html.push_str(auto_fit_script());
    html.push_str("</body></html>");
    Ok(html)
}

fn build_custom_html(template: &LabelTemplate, data: &Value) -> Result<String, String> {
    let html = template
        .html
        .as_ref()
        .ok_or_else(|| "HTML 模板缺少 html 内容".to_string())?;
    let content = variable::interpolate_text(&html.content, data);
    let css = html
        .css
        .as_deref()
        .map(|css| variable::interpolate_text(css, data))
        .unwrap_or_default();

    Ok(format!(
        "<!doctype html><html><head><meta charset=\"utf-8\" /><style>{}{}</style></head><body>{}<script>window.__LABEL_READY__=true;</script></body></html>",
        css_reset(),
        sanitize_html_css(&css),
        sanitize_html_css(&content)
    ))
}

fn component_html(component: &LabelComponent, data: &Value, dpi: u32) -> Result<String, String> {
    if !component_is_visible(component) {
        return Ok(String::new());
    }

    match component {
        LabelComponent::Text(component) => {
            let text = component
                .binding
                .as_deref()
                .and_then(|binding| variable::resolve_binding(data, binding))
                .or_else(|| {
                    component
                        .text
                        .as_deref()
                        .map(|text| variable::interpolate_text(text, data))
                })
                .unwrap_or_default();
            let mut style = base_style(&component.base, dpi);
            if let Some(font_size) = component.style.font_size_pt {
                style.push_str(&format!("font-size:{}px;", pt_to_px(font_size, dpi)));
            }
            if let Some(font_family) = &component.style.font_family {
                style.push_str(&format!("font-family:{};", sanitize_css_value(font_family)));
            }
            if let Some(line_height) = component.style.line_height {
                style.push_str(&format!("line-height:{line_height};"));
            }
            let auto_fit_attrs = if component.style.auto_fit.unwrap_or(false) {
                let base_font_size = pt_to_px(component.style.font_size_pt.unwrap_or(9.0), dpi);
                let min_font_size = pt_to_px(component.style.min_font_size_pt.unwrap_or(6.0), dpi);
                let max_font_size = pt_to_px(
                    component
                        .style
                        .max_font_size_pt
                        .unwrap_or(component.style.font_size_pt.unwrap_or(9.0)),
                    dpi,
                );
                format!(
                    " data-auto-fit=\"true\" data-font-size-px=\"{base_font_size}\" data-min-font-size-px=\"{min_font_size}\" data-max-font-size-px=\"{max_font_size}\""
                )
            } else {
                String::new()
            };
            if component.style.bold.unwrap_or(false) {
                style.push_str("font-weight:700;");
            }
            if component.style.italic.unwrap_or(false) {
                style.push_str("font-style:italic;");
            }
            if component.style.multiline.unwrap_or(false) {
                style.push_str("white-space:pre-wrap;");
            } else {
                style.push_str("white-space:nowrap;");
            }
            style.push_str("display:flex;flex-direction:column;");
            style.push_str(&format!(
                "align-items:{};justify-content:{};",
                horizontal_flex_align(component.style.align.as_deref()),
                vertical_flex_align(component.style.vertical_align.as_deref())
            ));
            if component.style.reverse.unwrap_or(false) {
                style.push_str("background:#000;color:#fff;");
            } else {
                if let Some(color) = &component.style.color {
                    style.push_str(&format!("color:{};", sanitize_css_value(color)));
                }
                if let Some(background) = &component.style.background {
                    style.push_str(&format!("background:{};", sanitize_css_value(background)));
                }
            }
            if let Some(border) = &component.style.border {
                style.push_str(&border_style(border));
            }
            if let Some(align) = &component.style.align {
                style.push_str(&format!("text-align:{};", sanitize_css_value(align)));
            }

            Ok(format!(
                "<div class=\"cmp text\" data-cmp-id=\"{}\"{} style=\"{}\"><span class=\"cmp-text-content\">{}</span></div>",
                escape_html(&component.base.id),
                auto_fit_attrs,
                style,
                escape_html(&text)
            ))
        }
        LabelComponent::Qrcode(component) => {
            let value = component
                .binding
                .as_deref()
                .and_then(|binding| variable::resolve_binding(data, binding))
                .or_else(|| {
                    component
                        .value
                        .as_deref()
                        .map(|value| variable::interpolate_text(value, data))
                })
                .unwrap_or_default();
            let mut style = base_style(&component.base, dpi);
            style.push_str("display:flex;align-items:center;justify-content:center;");
            let svg = qrcode_svg(&value, component.error_correction.as_deref())?;
            Ok(format!(
                "<div class=\"cmp qrcode\" data-cmp-id=\"{}\" data-qr-value=\"{}\" style=\"{}\">{}</div>",
                escape_html(&component.base.id),
                escape_html(&value),
                style,
                svg
            ))
        }
        LabelComponent::Barcode(component) => {
            let value = component
                .binding
                .as_deref()
                .and_then(|binding| variable::resolve_binding(data, binding))
                .or_else(|| {
                    component
                        .value
                        .as_deref()
                        .map(|value| variable::interpolate_text(value, data))
                })
                .unwrap_or_default();
            let mut style = base_style(&component.base, dpi);
            style.push_str("display:flex;flex-direction:column;align-items:stretch;justify-content:center;background:#fff;");
            let svg = barcode::barcode_svg(&value, component.format.as_deref())?;
            let text = if component.show_text.unwrap_or(false) {
                let font_size = pt_to_px(7.0, dpi);
                format!(
                    "<div class=\"barcode-text\" style=\"font-size:{font_size}px;text-align:center;line-height:1.1;white-space:nowrap;\">{}</div>",
                    escape_html(&value)
                )
            } else {
                String::new()
            };
            Ok(format!(
                "<div class=\"cmp barcode\" data-cmp-id=\"{}\" data-barcode-value=\"{}\" style=\"{}\"><div style=\"flex:1;min-height:0;\">{}</div>{}</div>",
                escape_html(&component.base.id),
                escape_html(&value),
                style,
                svg,
                text
            ))
        }
        LabelComponent::Rect(component) => {
            let mut style = base_style(&component.base, dpi);
            if let Some(background) = &component.style.background {
                style.push_str(&format!("background:{};", sanitize_css_value(background)));
            }
            if let Some(border) = &component.style.border {
                style.push_str(&border_style(border));
            }
            Ok(format!(
                "<div class=\"cmp rect\" data-cmp-id=\"{}\" style=\"{}\"></div>",
                escape_html(&component.base.id),
                style
            ))
        }
    }
}

fn base_style(base: &ComponentBase, dpi: u32) -> String {
    let mut style = format!(
        "position:absolute;box-sizing:border-box;left:{}px;top:{}px;width:{}px;height:{}px;overflow:hidden;",
        mm_to_px(base.x_mm, dpi),
        mm_to_px(base.y_mm, dpi),
        mm_to_px(base.width_mm, dpi),
        mm_to_px(base.height_mm, dpi)
    );
    if let Some(z_index) = base.z_index {
        style.push_str(&format!("z-index:{z_index};"));
    }
    if let Some(rotate) = base.rotate {
        style.push_str(&format!(
            "transform:rotate({rotate}deg);transform-origin:center;"
        ));
    }
    if base.visible == Some(false) {
        style.push_str("display:none;");
    }
    style
}

fn component_is_visible(component: &LabelComponent) -> bool {
    let base = match component {
        LabelComponent::Text(component) => &component.base,
        LabelComponent::Qrcode(component) => &component.base,
        LabelComponent::Barcode(component) => &component.base,
        LabelComponent::Rect(component) => &component.base,
    };
    base.visible != Some(false)
}

fn border_style(border: &BorderStyle) -> String {
    format!(
        "border:{}px {} {};",
        border.width_px,
        sanitize_css_value(border.style.as_deref().unwrap_or("solid")),
        sanitize_css_value(&border.color)
    )
}

fn horizontal_flex_align(align: Option<&str>) -> &'static str {
    match align {
        Some("center") => "center",
        Some("right") => "flex-end",
        _ => "flex-start",
    }
}

fn vertical_flex_align(align: Option<&str>) -> &'static str {
    match align {
        Some("middle") => "center",
        Some("bottom") => "flex-end",
        _ => "flex-start",
    }
}

fn pt_to_px(pt: f64, dpi: u32) -> u32 {
    (pt / 72.0 * f64::from(dpi)).round().max(1.0) as u32
}

fn css_reset() -> &'static str {
    "*{box-sizing:border-box;}html,body{width:100%;height:100%;margin:0;padding:0;background:#fff;}body{font-family:\"Microsoft YaHei\",Arial,sans-serif;color:#000;}img,svg{max-width:100%;max-height:100%;}.cmp-text-content{display:block;width:100%;max-width:100%;overflow:hidden;text-overflow:ellipsis;line-height:inherit;}"
}

fn qrcode_svg(value: &str, error_correction: Option<&str>) -> Result<String, String> {
    let ecc = match error_correction.unwrap_or("M") {
        "L" => QrCodeEcc::Low,
        "Q" => QrCodeEcc::Quartile,
        "H" => QrCodeEcc::High,
        _ => QrCodeEcc::Medium,
    };
    let code = QrCode::encode_text(value, ecc).map_err(|_| "生成二维码 SVG 失败".to_string())?;
    let size = code.size();
    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {size} {size}\" width=\"100%\" height=\"100%\" shape-rendering=\"crispEdges\"><rect width=\"{size}\" height=\"{size}\" fill=\"#fff\"/>"
    );
    for y in 0..size {
        for x in 0..size {
            if code.get_module(x, y) {
                svg.push_str(&format!(
                    "<rect x=\"{x}\" y=\"{y}\" width=\"1\" height=\"1\" fill=\"#000\"/>"
                ));
            }
        }
    }
    svg.push_str("</svg>");
    Ok(svg)
}

fn auto_fit_script() -> &'static str {
    r#"<script>
(async function(){
  if (document.fonts && document.fonts.ready) {
    await document.fonts.ready;
  }
  const fit = (el) => {
    const target = el.querySelector('.cmp-text-content') || el;
    const min = Number(el.dataset.minFontSizePx || 8);
    const max = Number(el.dataset.maxFontSizePx || el.dataset.fontSizePx || 34);
    let low = Math.min(min, max);
    let high = Math.max(min, max);
    for (let i = 0; i < 12; i += 1) {
      const mid = (low + high) / 2;
      target.style.fontSize = `${mid}px`;
      const fits = target.scrollWidth <= el.clientWidth + 1 && target.scrollHeight <= el.clientHeight + 1;
      if (fits) {
        low = mid;
      } else {
        high = mid;
      }
    }
    target.style.fontSize = `${low.toFixed(2)}px`;
  };
  document.querySelectorAll('[data-auto-fit="true"]').forEach(fit);
  window.__LABEL_READY__ = true;
})();
</script>"#
}

pub fn escape_html(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn sanitize_css_value(value: &str) -> String {
    value
        .chars()
        .filter(|ch| {
            ch.is_ascii_alphanumeric()
                || matches!(ch, '#' | '-' | '_' | ',' | '.' | '%' | '(' | ')' | ' ')
        })
        .collect()
}

fn sanitize_html_css(value: &str) -> String {
    value
        .replace("<script", "&lt;script")
        .replace("</script", "&lt;/script")
        .replace("javascript:", "")
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::template::defaults;

    use super::*;

    #[test]
    fn builds_structured_html_with_bound_value() {
        let template = defaults::asset_50x30_template();
        let html = build_label_html(
            &template,
            &json!({
                "assetCode": "FA-2026-0001",
                "assetName": "ThinkPad X1",
                "department": "IT"
            }),
            true,
        )
        .expect("构建 HTML 失败");

        assert!(html.contains("ThinkPad X1"));
        assert!(html.contains("data-qr-value=\"FA-2026-0001\""));
        assert!(html.contains("data-auto-fit=\"true\""));
        assert!(html.contains("class=\"cmp-text-content\""));
        assert!(html.contains("width:400px;height:240px"));
        assert!(html.contains("left:16px;top:16px;width:256px;height:40px"));
        assert!(html.contains("background-size:80px 80px,80px 80px"));
    }

    #[test]
    fn interpolates_structured_text_component_template() {
        let mut template = defaults::asset_50x30_template();
        if let LabelComponent::Text(component) = &mut template.components[0] {
            component.binding = None;
            component.text = Some("使用人:{{ assetName }}".to_string());
        }

        let html = build_label_html(
            &template,
            &json!({
                "assetName": "王五"
            }),
            false,
        )
        .expect("构建 HTML 失败");

        assert!(html.contains("使用人:王五"));
    }

    #[test]
    fn builds_text_html_with_vertical_middle_alignment() {
        let mut template = defaults::asset_50x30_template();
        if let LabelComponent::Text(component) = &mut template.components[0] {
            component.style.vertical_align = Some("middle".to_string());
            component.style.align = Some("center".to_string());
            component.style.line_height = Some(1.1);
        }

        let html = build_label_html(&template, &json!({}), false).expect("构建 HTML 失败");

        assert!(html.contains("align-items:center;justify-content:center;"));
        assert!(html.contains("line-height:1.1;"));
    }

    #[test]
    fn skips_hidden_component_in_html() {
        let mut template = defaults::asset_50x30_template();
        if let LabelComponent::Text(component) = &mut template.components[0] {
            component.base.visible = Some(false);
        }

        let html = build_label_html(&template, &json!({}), false).expect("构建 HTML 失败");

        assert!(!html.contains("data-cmp-id=\"title\""));
    }
}
