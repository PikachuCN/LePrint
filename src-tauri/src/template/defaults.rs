use super::schema::{
    BorderStyle, ComponentBase, LabelComponent, LabelLayout, LabelSize, LabelTemplate,
    QrCodeComponent, RectComponent, RectStyle, TemplateMode, TemplateParam, TemplateParamType,
    TextComponent, TextStyle,
};

const DEFAULT_TIME: &str = "2026-05-10T12:00:00+08:00";

pub fn asset_50x30_template() -> LabelTemplate {
    LabelTemplate {
        id: "asset-50x30".to_string(),
        name: "固定资产标签 50x30".to_string(),
        mode: TemplateMode::Structured,
        version: 1,
        size: LabelSize {
            width_mm: 50.0,
            height_mm: 30.0,
            dpi: 203,
        },
        layout: LabelLayout {
            rotation: Some(0),
            mirror_x: Some(false),
            mirror_y: Some(false),
            ..LabelLayout::default()
        },
        params: vec![
            param("assetCode", true),
            param("assetName", true),
            param("department", false),
        ],
        components: vec![
            text(
                "title",
                2.0,
                2.0,
                32.0,
                5.0,
                Some("固定资产"),
                None,
                11.0,
                true,
                false,
            ),
            text(
                "assetName",
                2.0,
                8.0,
                32.0,
                6.0,
                None,
                Some("assetName"),
                10.0,
                true,
                true,
            ),
            text(
                "assetCode",
                2.0,
                15.0,
                32.0,
                5.0,
                None,
                Some("assetCode"),
                8.0,
                false,
                true,
            ),
            text(
                "department",
                2.0,
                21.0,
                32.0,
                5.0,
                None,
                Some("department"),
                8.0,
                false,
                false,
            ),
            LabelComponent::Qrcode(Box::new(QrCodeComponent {
                base: base("qr", 36.0, 5.0, 12.0, 12.0),
                value: None,
                binding: Some("assetCode".to_string()),
                error_correction: Some("M".to_string()),
                style: None,
            })),
            LabelComponent::Rect(Box::new(RectComponent {
                base: base("border", 0.5, 0.5, 49.0, 29.0),
                style: RectStyle {
                    border: Some(BorderStyle {
                        width_px: 1,
                        color: "#000".to_string(),
                        style: None,
                    }),
                    background: None,
                },
            })),
        ],
        html: None,
        print_settings: None,
        test_data: vec![serde_json::json!({
            "assetCode": "FA-2026-0001",
            "assetName": "ThinkPad X1",
            "department": "IT 部门"
        })],
        created_at: DEFAULT_TIME.to_string(),
        updated_at: DEFAULT_TIME.to_string(),
    }
}

fn param(name: &str, required: bool) -> TemplateParam {
    TemplateParam {
        name: name.to_string(),
        param_type: TemplateParamType::String,
        required,
        default_value: None,
        description: None,
    }
}

#[allow(clippy::too_many_arguments)]
fn text(
    id: &str,
    x_mm: f64,
    y_mm: f64,
    width_mm: f64,
    height_mm: f64,
    text: Option<&str>,
    binding: Option<&str>,
    font_size_pt: f64,
    bold: bool,
    auto_fit: bool,
) -> LabelComponent {
    LabelComponent::Text(Box::new(TextComponent {
        base: base(id, x_mm, y_mm, width_mm, height_mm),
        text: text.map(ToString::to_string),
        binding: binding.map(ToString::to_string),
        style: TextStyle {
            font_size_pt: Some(font_size_pt),
            bold: Some(bold),
            auto_fit: Some(auto_fit),
            ..TextStyle::default()
        },
    }))
}

fn base(id: &str, x_mm: f64, y_mm: f64, width_mm: f64, height_mm: f64) -> ComponentBase {
    ComponentBase {
        id: id.to_string(),
        x_mm,
        y_mm,
        width_mm,
        height_mm,
        name: None,
        rotate: None,
        visible: None,
        z_index: None,
        locked: None,
    }
}
