use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LabelTemplate {
    pub id: String,
    pub name: String,
    pub mode: TemplateMode,
    pub version: u32,
    pub size: LabelSize,
    pub layout: LabelLayout,
    pub params: Vec<TemplateParam>,
    pub components: Vec<LabelComponent>,
    pub html: Option<HtmlTemplate>,
    pub print_settings: Option<TemplatePrintSettings>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub test_data: Vec<Value>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TemplateMode {
    Structured,
    Html,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LabelSize {
    pub width_mm: f64,
    pub height_mm: f64,
    pub dpi: u32,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LabelLayout {
    pub margin_left_mm: Option<f64>,
    pub margin_top_mm: Option<f64>,
    pub margin_right_mm: Option<f64>,
    pub margin_bottom_mm: Option<f64>,
    pub rotation: Option<u16>,
    pub mirror_x: Option<bool>,
    pub mirror_y: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TemplateParam {
    pub name: String,
    #[serde(rename = "type")]
    pub param_type: TemplateParamType,
    pub required: bool,
    pub default_value: Option<Value>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TemplateParamType {
    String,
    Number,
    Date,
    Boolean,
    Object,
    Array,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HtmlTemplate {
    pub content: String,
    pub css: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TemplatePrintSettings {
    pub printer_name: Option<String>,
    pub paper_id: Option<String>,
    pub paper_name: Option<String>,
    pub paper_width_mm: Option<f64>,
    pub paper_height_mm: Option<f64>,
    pub dpi: Option<u32>,
    pub scale_x: Option<f64>,
    pub scale_y: Option<f64>,
    pub placement: Option<String>,
    pub offset_x_mm: Option<f64>,
    pub offset_y_mm: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum LabelComponent {
    Text(Box<TextComponent>),
    Qrcode(Box<QrCodeComponent>),
    Barcode(Box<BarcodeComponent>),
    Rect(Box<RectComponent>),
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ComponentBase {
    pub id: String,
    pub x_mm: f64,
    pub y_mm: f64,
    pub width_mm: f64,
    pub height_mm: f64,
    pub name: Option<String>,
    pub rotate: Option<f64>,
    pub visible: Option<bool>,
    pub z_index: Option<i32>,
    pub locked: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TextComponent {
    #[serde(flatten)]
    pub base: ComponentBase,
    pub text: Option<String>,
    pub binding: Option<String>,
    pub style: TextStyle,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QrCodeComponent {
    #[serde(flatten)]
    pub base: ComponentBase,
    pub value: Option<String>,
    pub binding: Option<String>,
    pub error_correction: Option<String>,
    pub style: Option<CodeStyle>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BarcodeComponent {
    #[serde(flatten)]
    pub base: ComponentBase,
    pub value: Option<String>,
    pub binding: Option<String>,
    pub format: Option<String>,
    pub show_text: Option<bool>,
    pub style: Option<CodeStyle>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RectComponent {
    #[serde(flatten)]
    pub base: ComponentBase,
    pub style: RectStyle,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TextStyle {
    pub font_family: Option<String>,
    pub font_size_pt: Option<f64>,
    pub min_font_size_pt: Option<f64>,
    pub max_font_size_pt: Option<f64>,
    pub auto_fit: Option<bool>,
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub reverse: Option<bool>,
    pub multiline: Option<bool>,
    pub line_height: Option<f64>,
    pub align: Option<String>,
    pub vertical_align: Option<String>,
    pub border: Option<BorderStyle>,
    pub background: Option<String>,
    pub color: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RectStyle {
    pub border: Option<BorderStyle>,
    pub background: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CodeStyle {
    pub border: Option<BorderStyle>,
    pub background: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BorderStyle {
    pub width_px: u32,
    pub color: String,
    pub style: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BorderStyleInput {
    width_px: Option<u32>,
    color: Option<String>,
    style: Option<String>,
}

impl Default for BorderStyle {
    fn default() -> Self {
        Self {
            width_px: 0,
            color: "#000".to_string(),
            style: Some("solid".to_string()),
        }
    }
}

impl<'de> Deserialize<'de> for BorderStyle {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let input = BorderStyleInput::deserialize(deserializer)?;
        Ok(Self {
            width_px: input.width_px.unwrap_or(0),
            color: input.color.unwrap_or_else(|| "#000".to_string()),
            style: Some(input.style.unwrap_or_else(|| "solid".to_string())),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deserializes_border_with_safe_defaults() {
        let border: BorderStyle = serde_json::from_str(r#"{"widthPx":1}"#).expect("解析边框失败");

        assert_eq!(border.width_px, 1);
        assert_eq!(border.color, "#000");
        assert_eq!(border.style.as_deref(), Some("solid"));
    }

    #[test]
    fn deserializes_legacy_template_without_test_data() {
        let template: LabelTemplate = serde_json::from_str(
            r#"{
                "id":"legacy",
                "name":"旧模板",
                "mode":"structured",
                "version":1,
                "size":{"widthMm":50,"heightMm":30,"dpi":203},
                "layout":{},
                "params":[],
                "components":[],
                "createdAt":"2026-05-10T12:00:00+08:00",
                "updatedAt":"2026-05-10T12:00:00+08:00"
            }"#,
        )
        .expect("旧模板应兼容缺省测试数据");

        assert!(template.test_data.is_empty());
    }
}
