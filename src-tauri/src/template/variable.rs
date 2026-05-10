use serde_json::Value;

pub fn resolve_binding(data: &Value, binding: &str) -> Option<String> {
    let mut current = data;

    for segment in binding.split('.') {
        if segment.trim().is_empty() {
            return None;
        }

        current = match current {
            Value::Object(map) => map.get(segment)?,
            Value::Array(items) => {
                let index = segment.parse::<usize>().ok()?;
                items.get(index)?
            }
            _ => return None,
        };
    }

    value_to_string(current)
}

pub fn interpolate_text(template: &str, data: &Value) -> String {
    let mut output = String::with_capacity(template.len());
    let mut rest = template;

    while let Some(start) = rest.find("{{") {
        output.push_str(&rest[..start]);
        let after_start = &rest[start + 2..];

        if let Some(end) = after_start.find("}}") {
            let binding = after_start[..end].trim();
            if let Some(value) = resolve_binding(data, binding) {
                output.push_str(&value);
            }
            rest = &after_start[end + 2..];
        } else {
            output.push_str(&rest[start..]);
            return output;
        }
    }

    output.push_str(rest);
    output
}

fn value_to_string(value: &Value) -> Option<String> {
    match value {
        Value::Null => None,
        Value::String(value) => Some(value.clone()),
        Value::Number(value) => Some(value.to_string()),
        Value::Bool(value) => Some(if *value { "true" } else { "false" }.to_string()),
        Value::Array(_) | Value::Object(_) => Some(value.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn resolves_nested_binding() {
        let data = json!({
            "receiver": {
                "name": "张三"
            }
        });

        assert_eq!(
            resolve_binding(&data, "receiver.name"),
            Some("张三".to_string())
        );
    }

    #[test]
    fn interpolates_missing_values_as_empty_text() {
        let data = json!({
            "assetCode": "FA-2026-0001"
        });

        assert_eq!(
            interpolate_text("资产：{{ assetCode }} / {{ department }}", &data),
            "资产：FA-2026-0001 / "
        );
    }
}
