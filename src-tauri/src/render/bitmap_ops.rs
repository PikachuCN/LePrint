use std::io::Cursor;

use base64::{engine::general_purpose::STANDARD, Engine};
use image::{ImageBuffer, ImageFormat, Rgba};

#[derive(Debug, Clone)]
pub struct Bitmap {
    pub width_px: u32,
    pub height_px: u32,
    pub dpi_x: u32,
    pub dpi_y: u32,
    pub rgba_bytes: Vec<u8>,
}

pub fn mm_to_px(mm: f64, dpi: u32) -> u32 {
    (mm / 25.4 * f64::from(dpi)).round().max(1.0) as u32
}

pub fn bitmap_to_png_data_url(bitmap: &Bitmap) -> Result<String, String> {
    let _dpi = (bitmap.dpi_x, bitmap.dpi_y);
    let image = ImageBuffer::<Rgba<u8>, _>::from_raw(
        bitmap.width_px,
        bitmap.height_px,
        bitmap.rgba_bytes.clone(),
    )
    .ok_or_else(|| "位图尺寸和 RGBA 数据长度不匹配".to_string())?;

    let mut bytes = Cursor::new(Vec::new());
    image
        .write_to(&mut bytes, ImageFormat::Png)
        .map_err(|error| format!("编码 PNG 失败：{error}"))?;

    Ok(format!(
        "data:image/png;base64,{}",
        STANDARD.encode(bytes.into_inner())
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_mm_to_px() {
        assert_eq!(mm_to_px(50.0, 203), 400);
        assert_eq!(mm_to_px(30.0, 203), 240);
    }
}
