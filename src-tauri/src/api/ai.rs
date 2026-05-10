use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use chrono::Utc;
use serde::{Deserialize, Serialize};

use crate::template::{
    schema::{
        ComponentBase, LabelComponent, LabelLayout, LabelSize, LabelTemplate, QrCodeComponent,
        TemplateMode, TemplateParam, TemplateParamType, TextComponent, TextStyle,
    },
    validator,
};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerateTemplateRequest {
    pub scenario: String,
    pub label_size: LabelSizeRequest,
    #[serde(default)]
    pub fields: Vec<AiField>,
    pub requirements: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LabelSizeRequest {
    pub width_mm: f64,
    pub height_mm: f64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiField {
    pub name: String,
    pub label: String,
    pub field_type: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerateTemplateResponse {
    pub template: LabelTemplate,
}

pub async fn generate(
    Json(request): Json<GenerateTemplateRequest>,
) -> Result<Json<GenerateTemplateResponse>, Response> {
    let template = mock_generate_template(&request)
        .map_err(|message| error_response(StatusCode::BAD_REQUEST, message))?;
    validator::validate_template(&template)
        .map_err(|message| error_response(StatusCode::BAD_REQUEST, message))?;

    Ok(Json(GenerateTemplateResponse { template }))
}

fn mock_generate_template(request: &GenerateTemplateRequest) -> Result<LabelTemplate, String> {
    if request.scenario.trim().is_empty() {
        return Err("场景不能为空".to_string());
    }
    if request.label_size.width_mm <= 0.0 || request.label_size.height_mm <= 0.0 {
        return Err("标签尺寸必须大于 0mm".to_string());
    }

    let now = Utc::now().to_rfc3339();
    let usable_width = (request.label_size.width_mm - 4.0).max(10.0);
    let mut components = vec![LabelComponent::Text(Box::new(TextComponent {
        base: base("title", 2.0, 2.0, usable_width * 0.68, 5.0),
        text: Some(request.scenario.clone()),
        binding: None,
        style: TextStyle {
            font_size_pt: Some(11.0),
            bold: Some(true),
            ..TextStyle::default()
        },
    }))];

    let mut params = Vec::new();
    let mut y = 8.0;
    for field in request.fields.iter().take(4) {
        params.push(TemplateParam {
            name: field.name.clone(),
            param_type: map_param_type(field.field_type.as_deref()),
            required: true,
            default_value: None,
            description: Some(field.label.clone()),
        });
        components.push(LabelComponent::Text(Box::new(TextComponent {
            base: base(
                &format!("text_{}", field.name),
                2.0,
                y,
                usable_width * 0.68,
                4.5,
            ),
            text: None,
            binding: Some(field.name.clone()),
            style: TextStyle {
                font_size_pt: Some(if y < 10.0 { 10.0 } else { 8.0 }),
                auto_fit: Some(true),
                bold: Some(y < 10.0),
                ..TextStyle::default()
            },
        })));
        y += 5.2;
    }

    if let Some(first_field) = request.fields.first() {
        components.push(LabelComponent::Qrcode(Box::new(QrCodeComponent {
            base: base(
                "qr",
                (request.label_size.width_mm - 14.0).max(2.0),
                5.0,
                12.0,
                12.0,
            ),
            value: None,
            binding: Some(first_field.name.clone()),
            error_correction: Some("M".to_string()),
        })));
    }

    if let Some(requirements) = &request.requirements {
        if requirements.contains("简洁") {
            components.push(LabelComponent::Text(Box::new(TextComponent {
                base: base(
                    "hint",
                    2.0,
                    request.label_size.height_mm - 5.0,
                    usable_width,
                    3.5,
                ),
                text: Some("自动生成模板".to_string()),
                binding: None,
                style: TextStyle {
                    font_size_pt: Some(6.0),
                    color: Some("#666".to_string()),
                    ..TextStyle::default()
                },
            })));
        }
    }

    Ok(LabelTemplate {
        id: format!("ai-{}", Utc::now().timestamp_millis()),
        name: format!(
            "{} {}x{}",
            request.scenario, request.label_size.width_mm, request.label_size.height_mm
        ),
        mode: TemplateMode::Structured,
        version: 1,
        size: LabelSize {
            width_mm: request.label_size.width_mm,
            height_mm: request.label_size.height_mm,
            dpi: 203,
        },
        layout: LabelLayout {
            rotation: Some(0),
            mirror_x: Some(false),
            mirror_y: Some(false),
            ..LabelLayout::default()
        },
        params,
        components,
        html: None,
        created_at: now.clone(),
        updated_at: now,
    })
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
    }
}

fn map_param_type(field_type: Option<&str>) -> TemplateParamType {
    match field_type.unwrap_or("string") {
        "number" => TemplateParamType::Number,
        "date" => TemplateParamType::Date,
        "boolean" => TemplateParamType::Boolean,
        "object" => TemplateParamType::Object,
        "array" => TemplateParamType::Array,
        _ => TemplateParamType::String,
    }
}

fn error_response(status: StatusCode, message: String) -> Response {
    (status, message).into_response()
}
