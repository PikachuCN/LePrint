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

#[derive(Debug, Clone)]
pub struct BitmapTransformOptions {
    pub rotation: u16,
    pub mirror_x: bool,
    pub mirror_y: bool,
    pub scale_x: f64,
    pub scale_y: f64,
    pub placement: BitmapPlacement,
    pub offset_x_mm: f64,
    pub offset_y_mm: f64,
    pub paper: Option<BitmapPaper>,
    pub crop: Option<BitmapCrop>,
    pub debug_grid: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BitmapPlacement {
    TopLeft,
    TopCenter,
    TopRight,
    MiddleLeft,
    Center,
    MiddleRight,
    BottomLeft,
    BottomCenter,
    BottomRight,
}

impl Default for BitmapPlacement {
    fn default() -> Self {
        Self::TopLeft
    }
}

impl BitmapPlacement {
    pub fn parse(value: Option<&str>) -> Self {
        match value {
            Some("topCenter") => Self::TopCenter,
            Some("topRight") => Self::TopRight,
            Some("middleLeft") => Self::MiddleLeft,
            Some("center") => Self::Center,
            Some("middleRight") => Self::MiddleRight,
            Some("bottomLeft") => Self::BottomLeft,
            Some("bottomCenter") => Self::BottomCenter,
            Some("bottomRight") => Self::BottomRight,
            _ => Self::TopLeft,
        }
    }
}

#[derive(Debug, Clone)]
pub struct BitmapPaper {
    pub width_mm: f64,
    pub height_mm: f64,
}

#[derive(Debug, Clone)]
pub struct BitmapCrop {
    pub x_px: u32,
    pub y_px: u32,
    pub width_px: u32,
    pub height_px: u32,
}

impl Default for BitmapTransformOptions {
    fn default() -> Self {
        Self {
            rotation: 0,
            mirror_x: false,
            mirror_y: false,
            scale_x: 1.0,
            scale_y: 1.0,
            placement: BitmapPlacement::TopLeft,
            offset_x_mm: 0.0,
            offset_y_mm: 0.0,
            paper: None,
            crop: None,
            debug_grid: false,
        }
    }
}

pub fn mm_to_px(mm: f64, dpi: u32) -> u32 {
    (mm / 25.4 * f64::from(dpi)).round().max(1.0) as u32
}

pub fn px_to_mm(px: u32, dpi: u32) -> f64 {
    f64::from(px) / f64::from(dpi.max(1)) * 25.4
}

pub fn bitmap_physical_size_mm(bitmap: &Bitmap) -> BitmapPaper {
    BitmapPaper {
        width_mm: px_to_mm(bitmap.width_px, bitmap.dpi_x),
        height_mm: px_to_mm(bitmap.height_px, bitmap.dpi_y),
    }
}

pub fn transform_bitmap(
    bitmap: &Bitmap,
    options: &BitmapTransformOptions,
) -> Result<Bitmap, String> {
    validate_bitmap(bitmap)?;

    let mut current = bitmap.clone();

    if let Some(crop) = &options.crop {
        current = crop_bitmap(&current, crop)?;
    }
    if options.mirror_x {
        current = mirror_x(&current)?;
    }
    if options.mirror_y {
        current = mirror_y(&current)?;
    }
    current = rotate(&current, options.rotation)?;
    if (options.scale_x - 1.0).abs() > f64::EPSILON || (options.scale_y - 1.0).abs() > f64::EPSILON
    {
        current = scale(&current, options.scale_x, options.scale_y)?;
    }
    let paper = resolve_output_paper(&current, options.paper.as_ref())?;
    current = place_on_paper(
        &current,
        &paper,
        options.placement,
        mm_to_signed_px(options.offset_x_mm, current.dpi_x),
        mm_to_signed_px(options.offset_y_mm, current.dpi_y),
    )?;
    if options.debug_grid {
        draw_debug_grid(&mut current)?;
    }

    Ok(current)
}

pub fn transform_bitmap_without_paper(
    bitmap: &Bitmap,
    options: &BitmapTransformOptions,
) -> Result<Bitmap, String> {
    validate_bitmap(bitmap)?;

    let mut current = bitmap.clone();

    if let Some(crop) = &options.crop {
        current = crop_bitmap(&current, crop)?;
    }
    if options.mirror_x {
        current = mirror_x(&current)?;
    }
    if options.mirror_y {
        current = mirror_y(&current)?;
    }
    current = rotate(&current, options.rotation)?;
    if (options.scale_x - 1.0).abs() > f64::EPSILON || (options.scale_y - 1.0).abs() > f64::EPSILON
    {
        current = scale(&current, options.scale_x, options.scale_y)?;
    }

    Ok(current)
}

pub fn place_bitmap_on_paper(
    bitmap: &Bitmap,
    options: &BitmapTransformOptions,
) -> Result<Bitmap, String> {
    let paper = resolve_output_paper(bitmap, options.paper.as_ref())?;
    let mut current = place_on_paper(
        bitmap,
        &paper,
        options.placement,
        mm_to_signed_px(options.offset_x_mm, bitmap.dpi_x),
        mm_to_signed_px(options.offset_y_mm, bitmap.dpi_y),
    )?;
    if options.debug_grid {
        draw_debug_grid(&mut current)?;
    }
    Ok(current)
}

pub fn resolve_output_paper(
    bitmap: &Bitmap,
    requested_paper: Option<&BitmapPaper>,
) -> Result<BitmapPaper, String> {
    let label_size = bitmap_physical_size_mm(bitmap);
    let paper = requested_paper.cloned().unwrap_or(label_size);
    if paper.width_mm <= 0.0 || paper.height_mm <= 0.0 {
        return Err("纸张宽高必须大于 0".to_string());
    }
    Ok(paper)
}

pub fn recommended_paper_for_template(
    width_mm: f64,
    height_mm: f64,
    rotation: u16,
    scale_x: f64,
    scale_y: f64,
) -> Result<BitmapPaper, String> {
    if width_mm <= 0.0 || height_mm <= 0.0 {
        return Err("模板宽高必须大于 0".to_string());
    }
    if scale_x <= 0.0 || scale_y <= 0.0 {
        return Err("位图缩放比例必须大于 0".to_string());
    }
    let (rotated_width, rotated_height) = match rotation {
        0 | 180 => (width_mm, height_mm),
        90 | 270 => (height_mm, width_mm),
        _ => return Err("位图旋转角度仅支持 0、90、180、270".to_string()),
    };

    Ok(BitmapPaper {
        width_mm: rotated_width * scale_x,
        height_mm: rotated_height * scale_y,
    })
}

pub fn bitmap_to_png_data_url(bitmap: &Bitmap) -> Result<String, String> {
    let bytes = bitmap_to_png_bytes(bitmap)?;

    Ok(format!("data:image/png;base64,{}", STANDARD.encode(bytes)))
}

pub fn bitmap_to_png_bytes(bitmap: &Bitmap) -> Result<Vec<u8>, String> {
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

    Ok(bytes.into_inner())
}

fn validate_bitmap(bitmap: &Bitmap) -> Result<(), String> {
    let expected = bitmap.width_px as usize * bitmap.height_px as usize * 4;
    if bitmap.rgba_bytes.len() != expected {
        return Err("位图尺寸和 RGBA 数据长度不匹配".to_string());
    }
    Ok(())
}

fn rotate(bitmap: &Bitmap, rotation: u16) -> Result<Bitmap, String> {
    match rotation {
        0 => Ok(bitmap.clone()),
        90 => rotate_90(bitmap),
        180 => rotate_180(bitmap),
        270 => rotate_270(bitmap),
        _ => Err("位图旋转角度仅支持 0、90、180、270".to_string()),
    }
}

fn rotate_90(bitmap: &Bitmap) -> Result<Bitmap, String> {
    let mut output = blank_bitmap(
        bitmap.height_px,
        bitmap.width_px,
        bitmap.dpi_x,
        bitmap.dpi_y,
    );
    for y in 0..bitmap.height_px {
        for x in 0..bitmap.width_px {
            copy_pixel(bitmap, &mut output, x, y, bitmap.height_px - 1 - y, x);
        }
    }
    Ok(output)
}

fn rotate_180(bitmap: &Bitmap) -> Result<Bitmap, String> {
    let mut output = blank_bitmap(
        bitmap.width_px,
        bitmap.height_px,
        bitmap.dpi_x,
        bitmap.dpi_y,
    );
    for y in 0..bitmap.height_px {
        for x in 0..bitmap.width_px {
            copy_pixel(
                bitmap,
                &mut output,
                x,
                y,
                bitmap.width_px - 1 - x,
                bitmap.height_px - 1 - y,
            );
        }
    }
    Ok(output)
}

fn rotate_270(bitmap: &Bitmap) -> Result<Bitmap, String> {
    let mut output = blank_bitmap(
        bitmap.height_px,
        bitmap.width_px,
        bitmap.dpi_x,
        bitmap.dpi_y,
    );
    for y in 0..bitmap.height_px {
        for x in 0..bitmap.width_px {
            copy_pixel(bitmap, &mut output, x, y, y, bitmap.width_px - 1 - x);
        }
    }
    Ok(output)
}

fn mirror_x(bitmap: &Bitmap) -> Result<Bitmap, String> {
    let mut output = blank_bitmap(
        bitmap.width_px,
        bitmap.height_px,
        bitmap.dpi_x,
        bitmap.dpi_y,
    );
    for y in 0..bitmap.height_px {
        for x in 0..bitmap.width_px {
            copy_pixel(bitmap, &mut output, x, y, bitmap.width_px - 1 - x, y);
        }
    }
    Ok(output)
}

fn mirror_y(bitmap: &Bitmap) -> Result<Bitmap, String> {
    let mut output = blank_bitmap(
        bitmap.width_px,
        bitmap.height_px,
        bitmap.dpi_x,
        bitmap.dpi_y,
    );
    for y in 0..bitmap.height_px {
        for x in 0..bitmap.width_px {
            copy_pixel(bitmap, &mut output, x, y, x, bitmap.height_px - 1 - y);
        }
    }
    Ok(output)
}

fn scale(bitmap: &Bitmap, scale_x: f64, scale_y: f64) -> Result<Bitmap, String> {
    if scale_x <= 0.0 || scale_y <= 0.0 {
        return Err("位图缩放比例必须大于 0".to_string());
    }

    let width_px = (f64::from(bitmap.width_px) * scale_x).round().max(1.0) as u32;
    let height_px = (f64::from(bitmap.height_px) * scale_y).round().max(1.0) as u32;
    let mut output = blank_bitmap(width_px, height_px, bitmap.dpi_x, bitmap.dpi_y);

    for y in 0..height_px {
        for x in 0..width_px {
            let source_x = ((f64::from(x) / scale_x).floor() as u32).min(bitmap.width_px - 1);
            let source_y = ((f64::from(y) / scale_y).floor() as u32).min(bitmap.height_px - 1);
            copy_pixel(bitmap, &mut output, source_x, source_y, x, y);
        }
    }

    Ok(output)
}

fn place_on_paper(
    bitmap: &Bitmap,
    paper: &BitmapPaper,
    placement: BitmapPlacement,
    offset_x_px: i32,
    offset_y_px: i32,
) -> Result<Bitmap, String> {
    if paper.width_mm <= 0.0 || paper.height_mm <= 0.0 {
        return Err("纸张宽高必须大于 0".to_string());
    }

    let mut output = blank_bitmap(
        mm_to_px(paper.width_mm, bitmap.dpi_x),
        mm_to_px(paper.height_mm, bitmap.dpi_y),
        bitmap.dpi_x,
        bitmap.dpi_y,
    );

    let base_x = placement_base_offset(
        output.width_px,
        bitmap.width_px,
        placement_axis_x(placement),
    );
    let base_y = placement_base_offset(
        output.height_px,
        bitmap.height_px,
        placement_axis_y(placement),
    );
    for y in 0..bitmap.height_px {
        for x in 0..bitmap.width_px {
            let target_x = x as i32 + base_x + offset_x_px;
            let target_y = y as i32 + base_y + offset_y_px;
            if target_x >= 0
                && target_y >= 0
                && target_x < output.width_px as i32
                && target_y < output.height_px as i32
            {
                copy_pixel(bitmap, &mut output, x, y, target_x as u32, target_y as u32);
            }
        }
    }

    Ok(output)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PlacementAxis {
    Start,
    Center,
    End,
}

fn placement_axis_x(placement: BitmapPlacement) -> PlacementAxis {
    match placement {
        BitmapPlacement::TopLeft | BitmapPlacement::MiddleLeft | BitmapPlacement::BottomLeft => {
            PlacementAxis::Start
        }
        BitmapPlacement::TopCenter | BitmapPlacement::Center | BitmapPlacement::BottomCenter => {
            PlacementAxis::Center
        }
        BitmapPlacement::TopRight | BitmapPlacement::MiddleRight | BitmapPlacement::BottomRight => {
            PlacementAxis::End
        }
    }
}

fn placement_axis_y(placement: BitmapPlacement) -> PlacementAxis {
    match placement {
        BitmapPlacement::TopLeft | BitmapPlacement::TopCenter | BitmapPlacement::TopRight => {
            PlacementAxis::Start
        }
        BitmapPlacement::MiddleLeft | BitmapPlacement::Center | BitmapPlacement::MiddleRight => {
            PlacementAxis::Center
        }
        BitmapPlacement::BottomLeft
        | BitmapPlacement::BottomCenter
        | BitmapPlacement::BottomRight => PlacementAxis::End,
    }
}

fn placement_base_offset(paper_px: u32, label_px: u32, axis: PlacementAxis) -> i32 {
    let free = paper_px as i32 - label_px as i32;
    match axis {
        PlacementAxis::Start => 0,
        PlacementAxis::Center => free / 2,
        PlacementAxis::End => free,
    }
}

fn crop_bitmap(bitmap: &Bitmap, crop: &BitmapCrop) -> Result<Bitmap, String> {
    if crop.width_px == 0 || crop.height_px == 0 {
        return Err("裁剪区域宽高必须大于 0".to_string());
    }
    if crop.x_px >= bitmap.width_px || crop.y_px >= bitmap.height_px {
        return Err("裁剪区域起点超出位图范围".to_string());
    }

    let width_px = crop.width_px.min(bitmap.width_px - crop.x_px);
    let height_px = crop.height_px.min(bitmap.height_px - crop.y_px);
    let mut output = blank_bitmap(width_px, height_px, bitmap.dpi_x, bitmap.dpi_y);

    for y in 0..height_px {
        for x in 0..width_px {
            copy_pixel(bitmap, &mut output, crop.x_px + x, crop.y_px + y, x, y);
        }
    }

    Ok(output)
}

fn draw_debug_grid(bitmap: &mut Bitmap) -> Result<(), String> {
    validate_bitmap(bitmap)?;
    let ten_mm_x = mm_to_px(10.0, bitmap.dpi_x).max(1);
    let ten_mm_y = mm_to_px(10.0, bitmap.dpi_y).max(1);

    for x in (0..bitmap.width_px).step_by(ten_mm_x as usize) {
        draw_vertical_line(bitmap, x, [178, 191, 230, 255]);
    }
    for y in (0..bitmap.height_px).step_by(ten_mm_y as usize) {
        draw_horizontal_line(bitmap, y, [178, 191, 230, 255]);
    }

    Ok(())
}

fn draw_vertical_line(bitmap: &mut Bitmap, x: u32, color: [u8; 4]) {
    for y in 0..bitmap.height_px {
        set_pixel(bitmap, x, y, color);
    }
}

fn draw_horizontal_line(bitmap: &mut Bitmap, y: u32, color: [u8; 4]) {
    for x in 0..bitmap.width_px {
        set_pixel(bitmap, x, y, color);
    }
}

fn blank_bitmap(width_px: u32, height_px: u32, dpi_x: u32, dpi_y: u32) -> Bitmap {
    let mut rgba_bytes = vec![255; width_px as usize * height_px as usize * 4];
    for alpha in rgba_bytes.iter_mut().skip(3).step_by(4) {
        *alpha = 255;
    }

    Bitmap {
        width_px,
        height_px,
        dpi_x,
        dpi_y,
        rgba_bytes,
    }
}

fn copy_pixel(
    source: &Bitmap,
    target: &mut Bitmap,
    source_x: u32,
    source_y: u32,
    target_x: u32,
    target_y: u32,
) {
    let color = get_pixel(source, source_x, source_y);
    set_pixel(target, target_x, target_y, color);
}

fn get_pixel(bitmap: &Bitmap, x: u32, y: u32) -> [u8; 4] {
    let index = pixel_index(bitmap.width_px, x, y);
    [
        bitmap.rgba_bytes[index],
        bitmap.rgba_bytes[index + 1],
        bitmap.rgba_bytes[index + 2],
        bitmap.rgba_bytes[index + 3],
    ]
}

fn set_pixel(bitmap: &mut Bitmap, x: u32, y: u32, color: [u8; 4]) {
    let index = pixel_index(bitmap.width_px, x, y);
    bitmap.rgba_bytes[index..index + 4].copy_from_slice(&color);
}

fn pixel_index(width_px: u32, x: u32, y: u32) -> usize {
    ((y * width_px + x) * 4) as usize
}

fn mm_to_signed_px(mm: f64, dpi: u32) -> i32 {
    (mm / 25.4 * f64::from(dpi)).round() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_mm_to_px() {
        assert_eq!(mm_to_px(50.0, 203), 400);
        assert_eq!(mm_to_px(30.0, 203), 240);
    }

    #[test]
    fn recommends_rotated_paper_size() {
        let normal =
            recommended_paper_for_template(40.0, 80.0, 0, 1.0, 1.0).expect("推导 0 度纸张失败");
        let rotated =
            recommended_paper_for_template(40.0, 80.0, 90, 1.0, 1.0).expect("推导 90 度纸张失败");
        let rotated_back =
            recommended_paper_for_template(40.0, 80.0, 270, 1.0, 1.0).expect("推导 270 度纸张失败");

        assert_eq!(normal.width_mm, 40.0);
        assert_eq!(normal.height_mm, 80.0);
        assert_eq!(rotated.width_mm, 80.0);
        assert_eq!(rotated.height_mm, 40.0);
        assert_eq!(rotated_back.width_mm, 80.0);
        assert_eq!(rotated_back.height_mm, 40.0);
    }

    #[test]
    fn recommended_paper_includes_scale_only_for_auto_paper() {
        let scaled =
            recommended_paper_for_template(40.0, 80.0, 90, 1.02, 0.98).expect("推导缩放纸张失败");

        assert_eq!(scaled.width_mm, 81.6);
        assert_eq!(scaled.height_mm, 39.2);
    }

    #[test]
    fn rotates_bitmap_90_degrees() {
        let bitmap = sample_bitmap_2x3();
        let rotated = transform_bitmap(
            &bitmap,
            &BitmapTransformOptions {
                rotation: 90,
                ..BitmapTransformOptions::default()
            },
        )
        .expect("旋转位图失败");

        assert_eq!(rotated.width_px, 3);
        assert_eq!(rotated.height_px, 2);
        assert_eq!(red_values(&rotated), vec![5, 3, 1, 6, 4, 2]);
    }

    #[test]
    fn mirrors_bitmap_x_axis() {
        let bitmap = sample_bitmap_2x3();
        let mirrored = transform_bitmap(
            &bitmap,
            &BitmapTransformOptions {
                mirror_x: true,
                ..BitmapTransformOptions::default()
            },
        )
        .expect("镜像位图失败");

        assert_eq!(red_values(&mirrored), vec![2, 1, 4, 3, 6, 5]);
    }

    #[test]
    fn offsets_bitmap_with_white_background() {
        let bitmap = sample_bitmap_2x3();
        let shifted = transform_bitmap(
            &bitmap,
            &BitmapTransformOptions {
                offset_x_mm: 25.4,
                ..BitmapTransformOptions::default()
            },
        )
        .expect("偏移位图失败");

        assert_eq!(red_values(&shifted), vec![255, 1, 255, 3, 255, 5]);
    }

    #[test]
    fn places_template_bitmap_on_paper_canvas() {
        let bitmap = sample_bitmap_2x3();
        let placed = transform_bitmap(
            &bitmap,
            &BitmapTransformOptions {
                paper: Some(BitmapPaper {
                    width_mm: 101.6,
                    height_mm: 76.2,
                }),
                offset_x_mm: 25.4,
                ..BitmapTransformOptions::default()
            },
        )
        .expect("贴放到纸张画布失败");

        assert_eq!(placed.width_px, 4);
        assert_eq!(placed.height_px, 3);
        assert_eq!(
            red_values(&placed),
            vec![255, 1, 2, 255, 255, 3, 4, 255, 255, 5, 6, 255]
        );
    }

    #[test]
    fn places_label_at_selected_paper_position() {
        let bitmap = sample_bitmap_2x3();
        let placed = transform_bitmap(
            &bitmap,
            &BitmapTransformOptions {
                paper: Some(BitmapPaper {
                    width_mm: 101.6,
                    height_mm: 76.2,
                }),
                placement: BitmapPlacement::BottomRight,
                ..BitmapTransformOptions::default()
            },
        )
        .expect("贴放位置应影响纸张画布落点");

        assert_eq!(placed.width_px, 4);
        assert_eq!(placed.height_px, 3);
        assert_eq!(
            red_values(&placed),
            vec![255, 255, 1, 2, 255, 255, 3, 4, 255, 255, 5, 6]
        );
    }

    #[test]
    fn offsets_are_applied_after_placement() {
        let bitmap = sample_bitmap_2x3();
        let placed = transform_bitmap(
            &bitmap,
            &BitmapTransformOptions {
                paper: Some(BitmapPaper {
                    width_mm: 101.6,
                    height_mm: 76.2,
                }),
                placement: BitmapPlacement::Center,
                offset_x_mm: 25.4,
                ..BitmapTransformOptions::default()
            },
        )
        .expect("偏移应在贴放位置基础上继续微调");

        assert_eq!(
            red_values(&placed),
            vec![255, 255, 1, 2, 255, 255, 3, 4, 255, 255, 5, 6]
        );
    }

    #[test]
    fn rotated_label_defaults_to_rotated_paper_canvas() {
        let bitmap = Bitmap {
            width_px: mm_to_px(40.0, 203),
            height_px: mm_to_px(80.0, 203),
            dpi_x: 203,
            dpi_y: 203,
            rgba_bytes: vec![255; mm_to_px(40.0, 203) as usize * mm_to_px(80.0, 203) as usize * 4],
        };

        let transformed = transform_bitmap(
            &bitmap,
            &BitmapTransformOptions {
                rotation: 90,
                ..BitmapTransformOptions::default()
            },
        )
        .expect("旋转并推导纸张失败");

        assert_eq!(transformed.width_px, mm_to_px(80.0, 203));
        assert_eq!(transformed.height_px, mm_to_px(40.0, 203));
    }

    #[test]
    fn clips_label_when_explicit_paper_is_smaller() {
        let bitmap = sample_bitmap_2x3();
        let clipped = transform_bitmap(
            &bitmap,
            &BitmapTransformOptions {
                paper: Some(BitmapPaper {
                    width_mm: 25.4,
                    height_mm: 25.4,
                }),
                ..BitmapTransformOptions::default()
            },
        )
        .expect("纸张小于标签时应生成裁切后的纸张画布");

        assert_eq!(clipped.width_px, 1);
        assert_eq!(clipped.height_px, 1);
        assert_eq!(red_values(&clipped), vec![1]);
    }

    #[test]
    fn explicit_paper_is_not_expanded_by_calibration_scale() {
        let bitmap = Bitmap {
            width_px: mm_to_px(40.0, 203),
            height_px: mm_to_px(80.0, 203),
            dpi_x: 203,
            dpi_y: 203,
            rgba_bytes: vec![255; mm_to_px(40.0, 203) as usize * mm_to_px(80.0, 203) as usize * 4],
        };

        let transformed = transform_bitmap(
            &bitmap,
            &BitmapTransformOptions {
                rotation: 90,
                scale_x: 1.02,
                scale_y: 1.0,
                paper: Some(BitmapPaper {
                    width_mm: 80.0,
                    height_mm: 40.0,
                }),
                ..BitmapTransformOptions::default()
            },
        )
        .expect("显式纸张不应被校准缩放撑大");

        assert_eq!(transformed.width_px, mm_to_px(80.0, 203));
        assert_eq!(transformed.height_px, mm_to_px(40.0, 203));
    }

    fn sample_bitmap_2x3() -> Bitmap {
        let mut rgba_bytes = Vec::new();
        for value in 1..=6 {
            rgba_bytes.extend_from_slice(&[value, 0, 0, 255]);
        }

        Bitmap {
            width_px: 2,
            height_px: 3,
            dpi_x: 1,
            dpi_y: 1,
            rgba_bytes,
        }
    }

    fn red_values(bitmap: &Bitmap) -> Vec<u8> {
        bitmap
            .rgba_bytes
            .chunks_exact(4)
            .map(|pixel| pixel[0])
            .collect()
    }
}
