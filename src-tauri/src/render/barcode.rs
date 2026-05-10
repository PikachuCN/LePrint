use barcoders::{
    generators::svg::SVG,
    sym::{code128::Code128, code39::Code39, ean13::EAN13, tf::TF},
};

#[derive(Debug, Clone)]
pub struct EncodedBarcode {
    pub modules: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarcodeFormat {
    Code128,
    Ean13,
    Code39,
    Itf,
    Upc,
}

impl BarcodeFormat {
    pub fn parse(format: Option<&str>) -> Self {
        match format.unwrap_or("CODE128").to_ascii_uppercase().as_str() {
            "EAN13" => Self::Ean13,
            "CODE39" => Self::Code39,
            "ITF" => Self::Itf,
            "UPC" => Self::Upc,
            _ => Self::Code128,
        }
    }
}

pub fn encode_barcode(value: &str, format: Option<&str>) -> Result<EncodedBarcode, String> {
    let format = BarcodeFormat::parse(format);
    match format {
        BarcodeFormat::Code128 => encode_code128(value),
        BarcodeFormat::Ean13 => encode_ean13(value),
        BarcodeFormat::Code39 => encode_code39(value),
        BarcodeFormat::Itf => encode_itf(value),
        BarcodeFormat::Upc => encode_upc(value),
    }
}

pub fn barcode_svg(value: &str, format: Option<&str>) -> Result<String, String> {
    let encoded = encode_barcode(value, format)?;
    SVG::new(80)
        .xmlns("http://www.w3.org/2000/svg".to_string())
        .generate(&encoded.modules)
        .map(|svg| {
            svg.replace(
                "<svg ",
                "<svg width=\"100%\" height=\"100%\" preserveAspectRatio=\"none\" ",
            )
        })
        .map_err(|_| "生成条形码 SVG 失败".to_string())
}

fn encode_code128(value: &str) -> Result<EncodedBarcode, String> {
    if value.is_empty() {
        return Err("条形码内容不能为空".to_string());
    }
    if !value.is_ascii() || value.chars().any(|ch| ch.is_ascii_control()) {
        return Err("CODE128 当前仅支持可打印 ASCII 字符".to_string());
    }

    let normalized_value = format!("\u{0181}{value}");
    let barcode = Code128::new(&normalized_value).map_err(|_| "CODE128 内容无效".to_string())?;
    Ok(EncodedBarcode {
        modules: barcode.encode(),
    })
}

fn encode_ean13(value: &str) -> Result<EncodedBarcode, String> {
    let normalized_value = only_digits(value);
    let barcode = EAN13::new(&normalized_value)
        .map_err(|_| "EAN13 必须是 12 位数字，或带正确校验位的 13 位数字".to_string())?;
    Ok(EncodedBarcode {
        modules: barcode.encode(),
    })
}

fn encode_code39(value: &str) -> Result<EncodedBarcode, String> {
    let normalized_value = value.to_ascii_uppercase();
    let barcode = Code39::new(&normalized_value)
        .map_err(|_| "CODE39 仅支持大写字母、数字、空格和 - . $ / + %".to_string())?;
    Ok(EncodedBarcode {
        modules: barcode.encode(),
    })
}

fn encode_itf(value: &str) -> Result<EncodedBarcode, String> {
    let normalized_value = only_digits(value);
    let barcode =
        TF::interleaved(&normalized_value).map_err(|_| "ITF 必须是数字内容".to_string())?;
    Ok(EncodedBarcode {
        modules: barcode.encode(),
    })
}

fn encode_upc(value: &str) -> Result<EncodedBarcode, String> {
    let digits = only_digits(value);
    if digits.len() != 11 && digits.len() != 12 {
        return Err("UPC 当前支持 11 位数字，或带正确校验位的 12 位数字".to_string());
    }
    let normalized_value = format!("0{digits}");
    let barcode = EAN13::new(&normalized_value).map_err(|_| "UPC 校验位无效".to_string())?;
    Ok(EncodedBarcode {
        modules: barcode.encode(),
    })
}

fn only_digits(value: &str) -> String {
    value.chars().filter(char::is_ascii_digit).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_code128_with_set_b_prefix() {
        let barcode = encode_barcode("FA-2026-0001", Some("CODE128")).expect("生成 CODE128 失败");

        assert!(!barcode.modules.is_empty());
    }

    #[test]
    fn rejects_non_ascii_code128() {
        let error = encode_barcode("测试", Some("CODE128")).expect_err("中文内容应被拒绝");

        assert!(error.contains("ASCII"));
    }
}
