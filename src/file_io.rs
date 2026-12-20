use std::path::{Path, PathBuf};

use image::imageops::FilterType;

use crate::draw::Canvas;

pub fn save_dialog(canvas: &Canvas) -> Result<Option<PathBuf>, String> {
    let Some(path) = rfd::FileDialog::new()
        .add_filter("PNG image", &["png"])
        .add_filter("JPEG image", &["jpg", "jpeg"])
        .set_file_name("drawing.png")
        .save_file()
    else {
        return Ok(None);
    };
    save_to(canvas, &path).map(Some)
}

pub fn save_to(canvas: &Canvas, path: &Path) -> Result<PathBuf, String> {
    if canvas.width == 0 || canvas.height == 0 {
        return Err("Холст пуст".to_string());
    }

    let mut path = path.to_path_buf();
    if path.extension().is_none() {
        path.set_extension("png");
    }

    let format = match path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .as_deref()
    {
        Some("jpg") | Some("jpeg") => image::ImageFormat::Jpeg,
        _ => image::ImageFormat::Png,
    };

    let mut data = Vec::with_capacity(canvas.pixels.len() * 3);
    for &color in &canvas.pixels {
        data.push((color >> 16) as u8);
        data.push((color >> 8) as u8);
        data.push(color as u8);
    }

    let image = image::RgbImage::from_raw(canvas.width as u32, canvas.height as u32, data)
        .ok_or_else(|| "Не удалось подготовить изображение".to_string())?;

    image
        .save_with_format(&path, format)
        .map_err(|e| format!("Не удалось сохранить файл: {e}"))?;

    Ok(path)
}

pub fn open_dialog() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .add_filter("Images", &["png", "jpg", "jpeg"])
        .pick_file()
}

pub fn load_canvas(path: &Path, max_w: usize, max_h: usize) -> Result<Canvas, String> {
    let image = image::open(path).map_err(|e| format!("Не удалось открыть файл: {e}"))?;
    let rgba = image.to_rgba8();
    let (width, height) = rgba.dimensions();
    if width == 0 || height == 0 {
        return Err("Файл содержит пустое изображение".to_string());
    }

    let max_w = max_w.max(1) as u32;
    let max_h = max_h.max(1) as u32;
    let scale = (max_w as f32 / width as f32)
        .min(max_h as f32 / height as f32)
        .min(1.0);

    let new_w = ((width as f32 * scale).round() as u32).clamp(1, max_w);
    let new_h = ((height as f32 * scale).round() as u32).clamp(1, max_h);
    let resized = if new_w != width || new_h != height {
        image::imageops::resize(&rgba, new_w, new_h, FilterType::Triangle)
    } else {
        rgba
    };

    Ok(Canvas::from_rgba(
        new_w as usize,
        new_h as usize,
        resized.as_raw(),
    ))
}
