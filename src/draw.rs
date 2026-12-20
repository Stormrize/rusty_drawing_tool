use font8x8::{BASIC_FONTS, UnicodeFonts};

pub const CANVAS_BACKGROUND: u32 = 0x00FFFFFF;

#[derive(Clone)]
pub struct CanvasSnapshot {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u32>,
}

pub struct Canvas {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u32>,
}

impl Canvas {
    pub fn new() -> Self {
        Self {
            width: 0,
            height: 0,
            pixels: Vec::new(),
        }
    }

    pub fn resize(&mut self, width: usize, height: usize) {
        if self.width == width && self.height == height {
            return;
        }

        let mut pixels = vec![CANVAS_BACKGROUND; width * height];
        let copy_w = self.width.min(width);
        let copy_h = self.height.min(height);
        for y in 0..copy_h {
            let old_row = y * self.width;
            let new_row = y * width;
            pixels[new_row..new_row + copy_w]
                .copy_from_slice(&self.pixels[old_row..old_row + copy_w]);
        }

        self.width = width;
        self.height = height;
        self.pixels = pixels;
    }

    pub fn snapshot(&self) -> CanvasSnapshot {
        CanvasSnapshot {
            width: self.width,
            height: self.height,
            pixels: self.pixels.clone(),
        }
    }

    pub fn restore(&mut self, snapshot: CanvasSnapshot) {
        self.width = snapshot.width;
        self.height = snapshot.height;
        self.pixels = snapshot.pixels;
    }

    pub fn restore_from(&mut self, snapshot: &CanvasSnapshot) {
        self.width = snapshot.width;
        self.height = snapshot.height;
        self.pixels.clone_from(&snapshot.pixels);
    }

    pub fn clear(&mut self) {
        self.pixels.fill(CANVAS_BACKGROUND);
    }

    pub fn from_rgba(width: usize, height: usize, rgba: &[u8]) -> Self {
        let mut pixels = Vec::with_capacity(width * height);
        for chunk in rgba.chunks_exact(4).take(width * height) {
            let a = chunk[3] as u32;
            let r = (chunk[0] as u32 * a + 255 * (255 - a)) / 255;
            let g = (chunk[1] as u32 * a + 255 * (255 - a)) / 255;
            let b = (chunk[2] as u32 * a + 255 * (255 - a)) / 255;
            pixels.push((r << 16) | (g << 8) | b);
        }
        while pixels.len() < width * height {
            pixels.push(CANVAS_BACKGROUND);
        }
        Self {
            width,
            height,
            pixels,
        }
    }

    pub fn blit_centered(&mut self, src: &Canvas) {
        if src.width == 0 || src.height == 0 || self.width == 0 || self.height == 0 {
            return;
        }
        let off_x = (self.width as i32 - src.width as i32) / 2;
        let off_y = (self.height as i32 - src.height as i32) / 2;
        for sy in 0..src.height {
            let dy = off_y + sy as i32;
            if dy < 0 || dy >= self.height as i32 {
                continue;
            }
            for sx in 0..src.width {
                let dx = off_x + sx as i32;
                if dx < 0 || dx >= self.width as i32 {
                    continue;
                }
                self.pixels[dy as usize * self.width + dx as usize] =
                    src.pixels[sy * src.width + sx];
            }
        }
    }

    pub fn set_pixel(&mut self, x: i32, y: i32, color: u32) {
        if x < 0 || y < 0 {
            return;
        }
        let (x, y) = (x as usize, y as usize);
        if x < self.width && y < self.height {
            self.pixels[y * self.width + x] = color;
        }
    }

    pub fn stamp(&mut self, cx: i32, cy: i32, diameter: u32, color: u32) {
        let size = diameter.max(1) as i32;
        let half = size / 2;
        let radius = size as f32 / 2.0;
        let radius_sq = radius * radius + 1e-6;

        for oy in -half..(size - half) {
            for ox in -half..(size - half) {
                let px = ox as f32 + 0.5;
                let py = oy as f32 + 0.5;
                if px * px + py * py <= radius_sq {
                    self.set_pixel(cx + ox, cy + oy, color);
                }
            }
        }
    }

    pub fn stroke_line(&mut self, from: (i32, i32), to: (i32, i32), diameter: u32, color: u32) {
        let mut x0 = from.0;
        let mut y0 = from.1;
        let (x1, y1) = to;
        let dx = (x1 - x0).abs();
        let dy = -(y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;

        loop {
            self.stamp(x0, y0, diameter, color);
            if x0 == x1 && y0 == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x0 += sx;
            }
            if e2 <= dx {
                err += dx;
                y0 += sy;
            }
        }
    }

    pub fn stroke_rect(&mut self, a: (i32, i32), b: (i32, i32), diameter: u32, color: u32) {
        let x0 = a.0.min(b.0);
        let x1 = a.0.max(b.0);
        let y0 = a.1.min(b.1);
        let y1 = a.1.max(b.1);

        self.stroke_line((x0, y0), (x1, y0), diameter, color);
        self.stroke_line((x1, y0), (x1, y1), diameter, color);
        self.stroke_line((x1, y1), (x0, y1), diameter, color);
        self.stroke_line((x0, y1), (x0, y0), diameter, color);
    }

    pub fn stroke_ellipse(&mut self, a: (i32, i32), b: (i32, i32), diameter: u32, color: u32) {
        let min_x = a.0.min(b.0);
        let max_x = a.0.max(b.0);
        let min_y = a.1.min(b.1);
        let max_y = a.1.max(b.1);

        let cx = (min_x + max_x) as f32 / 2.0;
        let cy = (min_y + max_y) as f32 / 2.0;
        let rx = (max_x - min_x) as f32 / 2.0;
        let ry = (max_y - min_y) as f32 / 2.0;

        if rx < 0.5 || ry < 0.5 {
            self.stroke_line(a, b, diameter, color);
            return;
        }

        let steps = ((std::f32::consts::PI * (rx + ry)).ceil() as i32 * 2).max(8);
        for i in 0..steps {
            let t = i as f32 / steps as f32 * std::f32::consts::TAU;
            let x = (cx + rx * t.cos()).round() as i32;
            let y = (cy + ry * t.sin()).round() as i32;
            self.stamp(x, y, diameter, color);
        }
    }

    pub fn draw_text(&mut self, anchor: (i32, i32), text: &str, scale: i32, color: u32) {
        let scale = scale.max(1);
        for_each_text_block(text, scale, |dx, dy| {
            for oy in 0..scale {
                for ox in 0..scale {
                    self.set_pixel(anchor.0 + dx + ox, anchor.1 + dy + oy, color);
                }
            }
        });
    }
}

/// Calls `f` once per lit font cell with offsets (in device pixels) relative to the text anchor.
/// The caller should draw a `scale`x`scale` block at each returned position.
pub fn for_each_text_block(text: &str, scale: i32, mut f: impl FnMut(i32, i32)) {
    let scale = scale.max(1);
    let mut cursor_x = 0;

    for ch in text.chars() {
        if let Some(glyph) = BASIC_FONTS.get(ch) {
            for (row, bits) in glyph.iter().enumerate() {
                for col in 0..8 {
                    if bits & (1 << col) != 0 {
                        f(cursor_x + col as i32 * scale, row as i32 * scale);
                    }
                }
            }
        }
        cursor_x += 8 * scale;
    }
}

pub fn text_width(text: &str, scale: i32) -> i32 {
    text.chars().count() as i32 * 8 * scale.max(1)
}

pub fn text_height(scale: i32) -> i32 {
    8 * scale.max(1)
}
