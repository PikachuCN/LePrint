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

    for component in &template.components {
        validate_component(component, template.size.width_mm, template.size.height_mm)?;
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
