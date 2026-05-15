use super::schema::{LabelComponent, LabelTemplate, TemplateMode};

pub fn validate_template(template: &LabelTemplate) -> Result<(), String> {
    if template.id.trim().is_empty() {
        return Err("模板 id 不能为空".to_string());
    }
    if template.name.trim().is_empty() {
        return Err("模板名称不能为空".to_string());
    }
    if template.size.width_mm <= 0.0 || template.size.height_mm <= 0.0 {
        return Err("模板尺寸必须大于 0mm".to_string());
    }
    if !matches!(template.size.dpi, 203 | 300 | 600) {
        return Err("模板 dpi 仅支持 203、300、600".to_string());
    }
    if matches!(template.mode, TemplateMode::Html) && template.html.is_none() {
        return Err("HTML 模板必须提供 html 内容".to_string());
    }
    validate_print_settings(template)?;
    validate_test_data(template)?;

    for component in &template.components {
        validate_component(component, template.size.width_mm, template.size.height_mm)?;
    }

    Ok(())
}

fn validate_print_settings(template: &LabelTemplate) -> Result<(), String> {
    let Some(settings) = &template.print_settings else {
        return Ok(());
    };

    if let Some(dpi) = settings.dpi {
        if !matches!(dpi, 203 | 300 | 600) {
            return Err("模板默认打印 DPI 仅支持 203、300、600".to_string());
        }
    }

    match (settings.paper_width_mm, settings.paper_height_mm) {
        (Some(width_mm), Some(height_mm)) if width_mm > 0.0 && height_mm > 0.0 => Ok(()),
        (Some(_), Some(_)) => Err("模板默认纸张尺寸必须大于 0mm".to_string()),
        (None, None) => Ok(()),
        _ => Err("模板默认纸张宽高必须同时填写".to_string()),
    }?;

    if settings.scale_x.is_some_and(|value| value <= 0.0)
        || settings.scale_y.is_some_and(|value| value <= 0.0)
    {
        return Err("模板默认缩放必须大于 0".to_string());
    }
    if let Some(placement) = settings.placement.as_deref() {
        let allowed = [
            "topLeft",
            "topCenter",
            "topRight",
            "middleLeft",
            "center",
            "middleRight",
            "bottomLeft",
            "bottomCenter",
            "bottomRight",
        ];
        if !allowed.contains(&placement) {
            return Err("模板默认贴放位置不受支持".to_string());
        }
    }

    Ok(())
}

fn validate_test_data(template: &LabelTemplate) -> Result<(), String> {
    if !template
        .test_data
        .iter()
        .all(|item| item.as_object().is_some())
    {
        return Err("模板测试数据必须是 JSON 对象数组".to_string());
    }
    Ok(())
}

fn validate_component(
    component: &LabelComponent,
    width_mm: f64,
    height_mm: f64,
) -> Result<(), String> {
    let base = match component {
        LabelComponent::Text(component) => &component.base,
        LabelComponent::Qrcode(component) => &component.base,
        LabelComponent::Barcode(component) => &component.base,
        LabelComponent::Rect(component) => &component.base,
    };

    if base.id.trim().is_empty() {
        return Err("组件 id 不能为空".to_string());
    }
    if base.width_mm <= 0.0 || base.height_mm <= 0.0 {
        return Err(format!("组件 {} 的尺寸必须大于 0mm", base.id));
    }
    if base.x_mm < 0.0 || base.y_mm < 0.0 {
        return Err(format!("组件 {} 的坐标不能为负数", base.id));
    }
    if base.x_mm + base.width_mm > width_mm || base.y_mm + base.height_mm > height_mm {
        return Err(format!("组件 {} 超出标签范围", base.id));
    }
    if let LabelComponent::Barcode(component) = component {
        validate_barcode_format(component.format.as_deref(), &base.id)?;
    }

    Ok(())
}

fn validate_barcode_format(format: Option<&str>, component_id: &str) -> Result<(), String> {
    let allowed = ["CODE128", "EAN13", "CODE39", "ITF", "UPC"];
    if let Some(format) = format {
        if !allowed.contains(&format.to_ascii_uppercase().as_str()) {
            return Err(format!("组件 {component_id} 的条形码格式不受支持"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::template::{defaults::asset_50x30_template, schema::TemplatePrintSettings};

    #[test]
    fn accepts_template_print_settings_with_paper_and_dpi() {
        let mut template = asset_50x30_template();
        template.print_settings = Some(TemplatePrintSettings {
            printer_name: Some("Xprinter XP-D35E".to_string()),
            paper_id: Some("80x40".to_string()),
            paper_name: Some("80mm x 40mm".to_string()),
            paper_width_mm: Some(80.0),
            paper_height_mm: Some(40.0),
            dpi: Some(300),
            ..TemplatePrintSettings::default()
        });

        assert!(validate_template(&template).is_ok());
    }

    #[test]
    fn rejects_invalid_template_print_settings_dpi() {
        let mut template = asset_50x30_template();
        template.print_settings = Some(TemplatePrintSettings {
            dpi: Some(299),
            ..TemplatePrintSettings::default()
        });

        let error = validate_template(&template).expect_err("非法 DPI 应该被拒绝");

        assert!(error.contains("默认打印 DPI"));
    }

    #[test]
    fn rejects_incomplete_template_print_settings_paper() {
        let mut template = asset_50x30_template();
        template.print_settings = Some(TemplatePrintSettings {
            paper_width_mm: Some(80.0),
            ..TemplatePrintSettings::default()
        });

        let error = validate_template(&template).expect_err("缺少纸张高度应该被拒绝");

        assert!(error.contains("纸张宽高必须同时填写"));
    }

    #[test]
    fn rejects_invalid_template_print_settings_scale() {
        let mut template = asset_50x30_template();
        template.print_settings = Some(TemplatePrintSettings {
            scale_x: Some(0.0),
            ..TemplatePrintSettings::default()
        });

        let error = validate_template(&template).expect_err("非法缩放应该被拒绝");

        assert!(error.contains("缩放"));
    }

    #[test]
    fn rejects_invalid_template_print_settings_placement() {
        let mut template = asset_50x30_template();
        template.print_settings = Some(TemplatePrintSettings {
            placement: Some("leftTop".to_string()),
            ..TemplatePrintSettings::default()
        });

        let error = validate_template(&template).expect_err("非法贴放位置应该被拒绝");

        assert!(error.contains("贴放位置"));
    }

    #[test]
    fn accepts_template_test_data_array() {
        let mut template = asset_50x30_template();
        template.test_data = vec![serde_json::json!({ "assetCode": "FA-2026-0001" })];

        assert!(validate_template(&template).is_ok());
    }

    #[test]
    fn rejects_non_object_template_test_data_item() {
        let mut template = asset_50x30_template();
        template.test_data = vec![serde_json::json!("FA-2026-0001")];

        let error = validate_template(&template).expect_err("非对象测试数据应该被拒绝");

        assert!(error.contains("测试数据"));
    }
}
