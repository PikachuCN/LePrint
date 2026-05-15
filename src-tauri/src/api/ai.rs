use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{path::Path, time::Duration};

use crate::{
    api::routes::ApiState,
    config::{self, AiConfig},
    template::{
        schema::{
            ComponentBase, LabelComponent, LabelLayout, LabelSize, LabelTemplate, QrCodeComponent,
            TemplateMode, TemplateParam, TemplateParamType, TextComponent, TextStyle,
        },
        validator,
    },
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

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LabelSizeRequest {
    pub width_mm: f64,
    pub height_mm: f64,
}

#[derive(Debug, Deserialize, Serialize)]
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
    pub source: &'static str,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AiSettingsResponse {
    pub enabled: bool,
    pub base_url: String,
    pub model: String,
    pub has_api_key: bool,
    pub timeout_secs: u64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateAiSettingsRequest {
    pub enabled: bool,
    pub base_url: String,
    pub model: String,
    pub api_key: Option<String>,
    pub timeout_secs: Option<u64>,
}

pub async fn generate(
    State(state): State<ApiState>,
    Json(request): Json<GenerateTemplateRequest>,
) -> Result<Json<GenerateTemplateResponse>, Response> {
    let ai_config = current_ai_config(&state);
    let (template, source) = if should_use_provider(&ai_config) {
        match generate_with_provider(&ai_config, &request).await {
            Ok(template) => (template, "provider"),
            Err(message) => {
                tracing::warn!(error = %sanitize_ai_error(&message), "AI provider 生成失败，已回退到本地 mock。");
                (
                    mock_generate_template(&request)
                        .map_err(|message| error_response(StatusCode::BAD_REQUEST, message))?,
                    "mock",
                )
            }
        }
    } else {
        (
            mock_generate_template(&request)
                .map_err(|message| error_response(StatusCode::BAD_REQUEST, message))?,
            "mock",
        )
    };
    validator::validate_template(&template)
        .map_err(|message| error_response(StatusCode::BAD_REQUEST, message))?;

    Ok(Json(GenerateTemplateResponse { template, source }))
}

pub async fn get_settings(State(state): State<ApiState>) -> Json<AiSettingsResponse> {
    Json(ai_settings_response(&current_ai_config(&state)))
}

pub async fn update_settings(
    State(state): State<ApiState>,
    Json(request): Json<UpdateAiSettingsRequest>,
) -> Result<Json<AiSettingsResponse>, Response> {
    let mut app_config =
        config::load_or_create(Path::new(&state.config_path)).map_err(config_io_error)?;
    app_config.ai = merge_ai_settings(app_config.ai, request)
        .map_err(|message| error_response(StatusCode::BAD_REQUEST, message))?;
    config::save(Path::new(&state.config_path), &app_config).map_err(config_io_error)?;

    Ok(Json(ai_settings_response(&app_config.ai)))
}

async fn generate_with_provider(
    config: &AiConfig,
    request: &GenerateTemplateRequest,
) -> Result<LabelTemplate, String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(config.timeout_secs.clamp(5, 180)))
        .build()
        .map_err(|error| format!("创建 AI HTTP 客户端失败：{error}"))?;
    let endpoint = format!("{}/chat/completions", config.base_url.trim_end_matches('/'));
    let response = client
        .post(endpoint)
        .bearer_auth(&config.api_key)
        .json(&json!({
            "model": config.model,
            "temperature": 0.2,
            "messages": [
                {
                    "role": "system",
                    "content": "你是标签模板 JSON 生成器。只返回一个符合 LabelTemplate schema 的 JSON 对象，不要返回 Markdown、解释或脚本。组件必须使用毫米坐标，mode 必须是 structured。"
                },
                {
                    "role": "user",
                    "content": build_provider_prompt(request)
                }
            ]
        }))
        .send()
        .await
        .map_err(|error| format!("调用 AI provider 失败：{error}"))?;

    let status = response.status();
    let body = response
        .text()
        .await
        .map_err(|error| format!("读取 AI provider 响应失败：{error}"))?;
    if !status.is_success() {
        return Err(format!("AI provider 返回 HTTP {status}"));
    }

    let content = extract_chat_content(&body)?;
    let template_json = extract_json_object(&content)?;
    let mut template: LabelTemplate = serde_json::from_str(template_json)
        .map_err(|error| format!("解析 AI 模板失败：{error}"))?;
    normalize_ai_template(&mut template, request);
    validator::validate_template(&template)?;
    Ok(template)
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
            style: None,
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
        print_settings: None,
        test_data: Vec::new(),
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
        locked: None,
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

fn config_io_error(error: std::io::Error) -> Response {
    error_response(
        StatusCode::INTERNAL_SERVER_ERROR,
        format!("保存 AI 配置失败：{error}"),
    )
}

fn should_use_provider(config: &AiConfig) -> bool {
    config.enabled
        && !config.api_key.trim().is_empty()
        && !config.base_url.trim().is_empty()
        && !config.model.trim().is_empty()
}

fn current_ai_config(state: &ApiState) -> AiConfig {
    config::load_or_create(Path::new(&state.config_path))
        .map(|config| config.ai)
        .unwrap_or_else(|_| state.ai.clone())
}

fn ai_settings_response(config: &AiConfig) -> AiSettingsResponse {
    AiSettingsResponse {
        enabled: config.enabled,
        base_url: config.base_url.clone(),
        model: config.model.clone(),
        has_api_key: !config.api_key.trim().is_empty(),
        timeout_secs: config.timeout_secs,
    }
}

fn merge_ai_settings(
    mut config: AiConfig,
    request: UpdateAiSettingsRequest,
) -> Result<AiConfig, String> {
    if request.base_url.trim().is_empty() {
        return Err("AI Base URL 不能为空".to_string());
    }
    if request.model.trim().is_empty() {
        return Err("AI 模型名称不能为空".to_string());
    }
    if request.enabled
        && request
            .api_key
            .as_deref()
            .unwrap_or(&config.api_key)
            .trim()
            .is_empty()
    {
        return Err("启用 AI provider 时必须填写 API Key".to_string());
    }

    config.enabled = request.enabled;
    config.base_url = request.base_url.trim().trim_end_matches('/').to_string();
    config.model = request.model.trim().to_string();
    config.timeout_secs = request
        .timeout_secs
        .unwrap_or(config.timeout_secs)
        .clamp(5, 180);
    if let Some(api_key) = request.api_key {
        config.api_key = api_key.trim().to_string();
    }
    Ok(config)
}

fn build_provider_prompt(request: &GenerateTemplateRequest) -> String {
    serde_json::to_string(&json!({
        "task": "生成一个可直接保存的 LabelTemplate JSON。",
        "scenario": request.scenario,
        "labelSize": request.label_size,
        "fields": request.fields,
        "requirements": request.requirements,
        "constraints": [
            "只允许输出 JSON 对象",
            "mode 必须为 structured",
            "size.dpi 必须为 203、300 或 600",
            "components 坐标字段必须使用 xMm、yMm、widthMm、heightMm",
            "不要输出任何可执行脚本",
            "不要加载外部网络资源"
        ]
    }))
    .unwrap_or_else(|_| "{}".to_string())
}

fn extract_chat_content(body: &str) -> Result<String, String> {
    let value: Value =
        serde_json::from_str(body).map_err(|error| format!("解析 AI 响应 JSON 失败：{error}"))?;
    value
        .get("choices")
        .and_then(|choices| choices.as_array())
        .and_then(|choices| choices.first())
        .and_then(|choice| choice.get("message"))
        .and_then(|message| message.get("content"))
        .and_then(Value::as_str)
        .map(ToString::to_string)
        .ok_or_else(|| "AI 响应缺少 choices[0].message.content".to_string())
}

fn extract_json_object(content: &str) -> Result<&str, String> {
    let start = content
        .find('{')
        .ok_or_else(|| "AI 输出中未找到 JSON 对象起点".to_string())?;
    let end = content
        .rfind('}')
        .ok_or_else(|| "AI 输出中未找到 JSON 对象终点".to_string())?;
    if end <= start {
        return Err("AI 输出 JSON 对象范围无效".to_string());
    }
    Ok(&content[start..=end])
}

fn normalize_ai_template(template: &mut LabelTemplate, request: &GenerateTemplateRequest) {
    let now = Utc::now().to_rfc3339();
    if template.id.trim().is_empty() {
        template.id = format!("ai-{}", Utc::now().timestamp_millis());
    }
    if template.name.trim().is_empty() {
        template.name = request.scenario.clone();
    }
    template.mode = TemplateMode::Structured;
    template.size.width_mm = request.label_size.width_mm;
    template.size.height_mm = request.label_size.height_mm;
    if !matches!(template.size.dpi, 203 | 300 | 600) {
        template.size.dpi = 203;
    }
    template.html = None;
    if template.created_at.trim().is_empty() {
        template.created_at = now.clone();
    }
    template.updated_at = now;
}

fn sanitize_ai_error(message: &str) -> String {
    let lower = message.to_ascii_lowercase();
    if lower.contains("bearer ") || lower.contains("api key") || lower.contains("apikey") {
        "AI provider 调用失败，错误信息包含敏感片段，已隐藏".to_string()
    } else {
        message.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_response_hides_api_key_value() {
        let config = AiConfig {
            api_key: "sk-test".to_string(),
            ..AiConfig::default()
        };

        let response = ai_settings_response(&config);

        assert!(response.has_api_key);
    }

    #[test]
    fn extracts_json_from_markdown_wrapped_content() {
        let content = "```json\n{\"id\":\"x\"}\n```";

        assert_eq!(
            extract_json_object(content).expect("提取 JSON 失败"),
            "{\"id\":\"x\"}"
        );
    }
}
