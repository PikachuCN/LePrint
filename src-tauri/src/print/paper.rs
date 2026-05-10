use serde::Serialize;

// 纸张尺寸统一使用毫米，避免前后端和打印驱动之间混用单位。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PaperSize {
    pub width_mm: f64,
    pub height_mm: f64,
}

pub fn mm_to_devmode_tenths(value: f64) -> Result<i16, String> {
    if !value.is_finite() || value <= 0.0 {
        return Err("纸张尺寸必须是大于 0 的毫米数".to_string());
    }

    let tenths = (value * 10.0).round();
    if tenths > i16::MAX as f64 {
        return Err("纸张尺寸超出 Windows DEVMODE 可表达范围".to_string());
    }

    Ok(tenths as i16)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_millimeters_to_devmode_tenths() {
        assert_eq!(mm_to_devmode_tenths(50.0).expect("换算失败"), 500);
        assert_eq!(mm_to_devmode_tenths(30.05).expect("换算失败"), 301);
    }

    #[test]
    fn rejects_invalid_paper_size() {
        assert!(mm_to_devmode_tenths(0.0).is_err());
        assert!(mm_to_devmode_tenths(f64::NAN).is_err());
    }
}
