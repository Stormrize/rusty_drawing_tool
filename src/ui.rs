use crate::draw::{self, Canvas};
use crate::icons::Icon;
use crate::state::{MAX_BRUSH, MIN_BRUSH, PALETTE, State, Tool, text_scale};

pub const TOOLBAR_WIDTH: i32 = 64;
pub const TOPBAR_HEIGHT: i32 = 72;

const TOOL_BUTTON_SIZE: i32 = 44;
const TOOL_BUTTON_GAP: i32 = 6;
const TOOL_BUTTON_TOP: i32 = 10;
const PADDING: i32 = 14;
const PREVIEW_SIZE: i32 = 36;
const TOP_BUTTON_HEIGHT: i32 = 32;
const TOP_BUTTON_PADDING: i32 = 8;
const TOP_BUTTON_GAP: i32 = 8;
const TOP_BUTTON_FONT_SCALE: i32 = 2;
const SWATCH_SIZE: i32 = 22;
const SWATCH_GAP: i32 = 6;
const SWATCH_COLS: i32 = 6;
const SLIDER_WIDTH: i32 = 150;
const SLIDER_HANDLE_RADIUS: i32 = 8;
const NUMBER_SCALE: i32 = 2;

const UI_BG: u32 = 0x001B1E22;
const PANEL_BG: u32 = 0x00282C31;
const PANEL_BORDER: u32 = 0x00363B42;
const BUTTON_BG: u32 = 0x0032383F;
const BUTTON_HOVER: u32 = 0x003F4650;
const SWATCH_HOVER: u32 = 0x00505762;
const ACCENT: u32 = 0x004A90D9;
const ACCENT_LIGHT: u32 = 0x0081B8EE;
const TRACK_BG: u32 = 0x00131619;
const TEXT: u32 = 0x00E8EAED;
const KNOB: u32 = 0x00F0F2F4;

const TOOLS: [Tool; 6] = [
    Tool::Pencil,
    Tool::Eraser,
    Tool::Line,
    Tool::Rectangle,
    Tool::Circle,
    Tool::Text,
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TopButton {
    Undo,
    Open,
    Save,
    Clear,
}

impl TopButton {
    const FROM_RIGHT: [TopButton; 4] = [
        TopButton::Clear,
        TopButton::Save,
        TopButton::Open,
        TopButton::Undo,
    ];

    pub fn label(self) -> &'static str {
        match self {
            TopButton::Undo => "UNDO",
            TopButton::Open => "OPEN",
            TopButton::Save => "SAVE",
            TopButton::Clear => "CLEAR",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w, h }
    }

    pub fn contains(&self, px: f64, py: f64) -> bool {
        px >= self.x as f64
            && px < self.right() as f64
            && py >= self.y as f64
            && py < self.bottom() as f64
    }

    pub fn right(&self) -> i32 {
        self.x + self.w
    }

    pub fn bottom(&self) -> i32 {
        self.y + self.h
    }

    fn expand(&self, amount: i32) -> Self {
        Self::new(
            self.x - amount,
            self.y - amount,
            self.w + amount * 2,
            self.h + amount * 2,
        )
    }
}

#[derive(Clone, Debug)]
pub struct SliderLayout {
    pub track: Rect,
    pub hit: Rect,
}

#[derive(Clone, Debug)]
pub struct Layout {
    pub toolbar: Rect,
    pub topbar: Rect,
    pub canvas: Rect,
    pub preview: Rect,
    pub tool_buttons: Vec<(Rect, Tool)>,
    pub swatches: Vec<(Rect, u32)>,
    pub slider: SliderLayout,
    pub size_text_pos: (i32, i32),
    pub top_buttons: Vec<(Rect, TopButton)>,
}

impl Layout {
    pub fn compute(window_w: u32, window_h: u32) -> Self {
        let w = window_w as i32;
        let h = window_h as i32;

        let toolbar = Rect::new(0, 0, TOOLBAR_WIDTH.min(w.max(0)), h.max(0));
        let topbar = Rect::new(
            TOOLBAR_WIDTH,
            0,
            (w - TOOLBAR_WIDTH).max(0),
            TOPBAR_HEIGHT.min(h.max(0)),
        );
        let canvas = Rect::new(
            TOOLBAR_WIDTH,
            TOPBAR_HEIGHT,
            (w - TOOLBAR_WIDTH).max(0),
            (h - TOPBAR_HEIGHT).max(0),
        );

        let button_x = (TOOLBAR_WIDTH - TOOL_BUTTON_SIZE) / 2;
        let mut tool_buttons = Vec::with_capacity(TOOLS.len());
        for (i, &tool) in TOOLS.iter().enumerate() {
            let y = TOOL_BUTTON_TOP + i as i32 * (TOOL_BUTTON_SIZE + TOOL_BUTTON_GAP);
            tool_buttons.push((
                Rect::new(button_x, y, TOOL_BUTTON_SIZE, TOOL_BUTTON_SIZE),
                tool,
            ));
        }

        let preview = Rect::new(
            TOOLBAR_WIDTH + PADDING,
            (TOPBAR_HEIGHT - PREVIEW_SIZE) / 2,
            PREVIEW_SIZE,
            PREVIEW_SIZE,
        );

        let swatch_x = preview.right() + 16;
        let rows = (PALETTE.len() as i32 + SWATCH_COLS - 1) / SWATCH_COLS;
        let swatch_y = (TOPBAR_HEIGHT - (rows * SWATCH_SIZE + (rows - 1) * SWATCH_GAP)) / 2;
        let mut swatches = Vec::with_capacity(PALETTE.len());
        for (i, &color) in PALETTE.iter().enumerate() {
            let col = i as i32 % SWATCH_COLS;
            let row = i as i32 / SWATCH_COLS;
            let x = swatch_x + col * (SWATCH_SIZE + SWATCH_GAP);
            let y = swatch_y + row * (SWATCH_SIZE + SWATCH_GAP);
            swatches.push((Rect::new(x, y, SWATCH_SIZE, SWATCH_SIZE), color));
        }

        let swatches_width = SWATCH_COLS * SWATCH_SIZE + (SWATCH_COLS - 1) * SWATCH_GAP;
        let slider_x = swatch_x + swatches_width + 24;
        let track = Rect::new(slider_x, TOPBAR_HEIGHT / 2 - 3, SLIDER_WIDTH, 6);
        let hit = Rect::new(track.x - 10, TOPBAR_HEIGHT / 2 - 16, SLIDER_WIDTH + 20, 32);
        let size_text_pos = (track.right() + 14, (TOPBAR_HEIGHT - 7 * NUMBER_SCALE) / 2);

        let mut top_buttons = Vec::with_capacity(TopButton::FROM_RIGHT.len());
        let mut bx = w - 12;
        for kind in TopButton::FROM_RIGHT {
            let button_w =
                draw::text_width(kind.label(), TOP_BUTTON_FONT_SCALE) + TOP_BUTTON_PADDING * 2;
            bx -= button_w;
            top_buttons.push((
                Rect::new(
                    bx,
                    (TOPBAR_HEIGHT - TOP_BUTTON_HEIGHT) / 2,
                    button_w,
                    TOP_BUTTON_HEIGHT,
                ),
                kind,
            ));
            bx -= TOP_BUTTON_GAP;
        }
        top_buttons.reverse();

        Self {
            toolbar,
            topbar,
            canvas,
            preview,
            tool_buttons,
            swatches,
            slider: SliderLayout { track, hit },
            size_text_pos,
            top_buttons,
        }
    }

    pub fn knob_x(&self, size: u32) -> i32 {
        let track = self.slider.track;
        let clamped = size.clamp(MIN_BRUSH, MAX_BRUSH);
        let ratio = (clamped - MIN_BRUSH) as f64 / (MAX_BRUSH - MIN_BRUSH) as f64;
        track.x + (ratio * track.w as f64).round() as i32
    }

    pub fn size_from_x(&self, x: f64) -> u32 {
        let track = self.slider.track;
        let ratio = ((x - track.x as f64) / track.w as f64).clamp(0.0, 1.0);
        let span = (MAX_BRUSH - MIN_BRUSH) as f64;
        MIN_BRUSH + (ratio * span).round() as u32
    }
}

pub fn render(buffer: &mut [u32], width: usize, height: usize, state: &State) {
    buffer.fill(UI_BG);
    let layout = Layout::compute(width as u32, height as u32);

    draw_canvas(buffer, width, height, &layout.canvas, &state.canvas);
    draw_text_preview(buffer, width, height, &layout, state);

    fill_rect(buffer, width, height, layout.toolbar, PANEL_BG);
    fill_rect(buffer, width, height, layout.topbar, PANEL_BG);

    fill_rect(
        buffer,
        width,
        height,
        Rect::new(layout.toolbar.right() - 1, 0, 1, layout.toolbar.h),
        PANEL_BORDER,
    );
    fill_rect(
        buffer,
        width,
        height,
        Rect::new(
            layout.topbar.x,
            layout.topbar.bottom() - 1,
            layout.topbar.w,
            1,
        ),
        PANEL_BORDER,
    );

    for &(rect, tool) in &layout.tool_buttons {
        draw_tool_button(buffer, width, height, state, tool, rect);
    }

    fill_rect(
        buffer,
        width,
        height,
        layout.preview.expand(2),
        PANEL_BORDER,
    );
    fill_rect(buffer, width, height, layout.preview, state.color);

    for &(rect, color) in &layout.swatches {
        let selected = state.color == color;
        let hovered = rect.contains(state.cursor.0, state.cursor.1);
        if selected {
            fill_rect(buffer, width, height, rect.expand(3), ACCENT_LIGHT);
            fill_rect(buffer, width, height, rect.expand(1), PANEL_BG);
        } else if hovered {
            fill_rect(buffer, width, height, rect.expand(2), SWATCH_HOVER);
        }
        fill_rect(buffer, width, height, rect, color);
    }

    draw_slider(buffer, width, height, &layout, state);

    for &(rect, kind) in &layout.top_buttons {
        draw_top_button(buffer, width, height, state, rect, kind);
    }
}

fn draw_canvas(buffer: &mut [u32], width: usize, height: usize, rect: &Rect, canvas: &Canvas) {
    if rect.w <= 0 || rect.h <= 0 || canvas.width == 0 || canvas.height == 0 {
        return;
    }

    let x0 = rect.x.max(0) as usize;
    let y0 = rect.y.max(0) as usize;
    let copy_w = (rect.w as usize).min(canvas.width);
    let copy_h = (rect.h as usize).min(canvas.height);

    for y in 0..copy_h {
        let dst_y = y0 + y;
        if dst_y >= height {
            break;
        }
        let dst_end = (x0 + copy_w).min(width);
        if x0 >= dst_end {
            break;
        }
        let len = dst_end - x0;
        let src_start = y * canvas.width;
        let dst_start = dst_y * width + x0;
        buffer[dst_start..dst_start + len]
            .copy_from_slice(&canvas.pixels[src_start..src_start + len]);
    }
}

fn draw_text_preview(
    buffer: &mut [u32],
    width: usize,
    height: usize,
    layout: &Layout,
    state: &State,
) {
    let Some(input) = &state.text_input else {
        return;
    };

    let scale = text_scale(state.brush_size);
    let ox = layout.canvas.x + input.anchor.0;
    let oy = layout.canvas.y + input.anchor.1;

    draw::for_each_text_block(&input.text, scale, |dx, dy| {
        fill_rect(
            buffer,
            width,
            height,
            Rect::new(ox + dx, oy + dy, scale, scale),
            state.color,
        );
    });

    let caret_x = ox + draw::text_width(&input.text, scale);
    fill_rect(
        buffer,
        width,
        height,
        Rect::new(caret_x, oy, 2, draw::text_height(scale)),
        state.color,
    );
}

fn draw_tool_button(
    buffer: &mut [u32],
    width: usize,
    height: usize,
    state: &State,
    tool: Tool,
    rect: Rect,
) {
    let selected = state.tool == tool;
    let hovered = rect.contains(state.cursor.0, state.cursor.1);
    let bg = if selected {
        ACCENT
    } else if hovered {
        BUTTON_HOVER
    } else {
        BUTTON_BG
    };

    fill_rect(buffer, width, height, rect, bg);
    stroke_rect(
        buffer,
        width,
        height,
        rect,
        2,
        if selected { ACCENT_LIGHT } else { PANEL_BORDER },
    );

    let icon = state.icons.for_tool(tool);
    let ix = rect.x + (rect.w - icon.width as i32) / 2;
    let iy = rect.y + (rect.h - icon.height as i32) / 2;
    blit_icon(buffer, width, height, icon, ix, iy);
}

fn draw_top_button(
    buffer: &mut [u32],
    width: usize,
    height: usize,
    state: &State,
    rect: Rect,
    kind: TopButton,
) {
    let hovered = rect.contains(state.cursor.0, state.cursor.1);
    let bg = if hovered { BUTTON_HOVER } else { BUTTON_BG };

    fill_rect(buffer, width, height, rect, bg);
    stroke_rect(buffer, width, height, rect, 1, PANEL_BORDER);

    let label = kind.label();
    let text_w = draw::text_width(label, TOP_BUTTON_FONT_SCALE);
    let text_h = draw::text_height(TOP_BUTTON_FONT_SCALE);
    let tx = rect.x + (rect.w - text_w) / 2;
    let ty = rect.y + (rect.h - text_h) / 2;
    draw_text_ui(
        buffer,
        width,
        height,
        tx,
        ty,
        label,
        TOP_BUTTON_FONT_SCALE,
        TEXT,
    );
}

fn draw_slider(buffer: &mut [u32], width: usize, height: usize, layout: &Layout, state: &State) {
    let track = layout.slider.track;
    let cy = track.y + track.h / 2;

    fill_rect(buffer, width, height, track, TRACK_BG);

    let knob_x = layout.knob_x(state.brush_size);
    fill_rect(
        buffer,
        width,
        height,
        Rect::new(track.x, track.y, (knob_x - track.x).max(0), track.h),
        ACCENT,
    );
    fill_circle(
        buffer,
        width,
        height,
        knob_x,
        cy,
        SLIDER_HANDLE_RADIUS,
        KNOB,
    );
    fill_circle(
        buffer,
        width,
        height,
        knob_x,
        cy,
        SLIDER_HANDLE_RADIUS - 3,
        ACCENT,
    );

    draw_number(
        buffer,
        width,
        height,
        layout.size_text_pos.0,
        layout.size_text_pos.1,
        NUMBER_SCALE,
        state.brush_size,
        TEXT,
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_text_ui(
    buffer: &mut [u32],
    width: usize,
    height: usize,
    x: i32,
    y: i32,
    text: &str,
    scale: i32,
    color: u32,
) {
    let scale = scale.max(1);
    draw::for_each_text_block(text, scale, |dx, dy| {
        fill_rect(
            buffer,
            width,
            height,
            Rect::new(x + dx, y + dy, scale, scale),
            color,
        );
    });
}

fn blit_icon(buffer: &mut [u32], width: usize, height: usize, icon: &Icon, x: i32, y: i32) {
    for row in 0..icon.height {
        for col in 0..icon.width {
            let dst_x = x + col as i32;
            let dst_y = y + row as i32;
            if dst_x < 0 || dst_y < 0 {
                continue;
            }
            let (dx, dy) = (dst_x as usize, dst_y as usize);
            if dx < width && dy < height {
                buffer[dy * width + dx] = icon.pixels[row * icon.width + col];
            }
        }
    }
}

fn fill_rect(buffer: &mut [u32], width: usize, height: usize, rect: Rect, color: u32) {
    if rect.w <= 0 || rect.h <= 0 {
        return;
    }

    let x0 = rect.x.max(0) as usize;
    let y0 = rect.y.max(0) as usize;
    let x1 = rect.right().clamp(0, width as i32) as usize;
    let y1 = rect.bottom().clamp(0, height as i32) as usize;
    if x0 >= x1 || y0 >= y1 || x0 >= width || y0 >= height {
        return;
    }

    for y in y0..y1 {
        let row = y * width;
        buffer[row + x0..row + x1].fill(color);
    }
}

fn stroke_rect(
    buffer: &mut [u32],
    width: usize,
    height: usize,
    rect: Rect,
    thickness: i32,
    color: u32,
) {
    if thickness <= 0 || rect.w <= 0 || rect.h <= 0 {
        return;
    }
    let t = thickness.min(rect.w).min(rect.h);
    fill_rect(
        buffer,
        width,
        height,
        Rect::new(rect.x, rect.y, rect.w, t),
        color,
    );
    fill_rect(
        buffer,
        width,
        height,
        Rect::new(rect.x, rect.bottom() - t, rect.w, t),
        color,
    );
    fill_rect(
        buffer,
        width,
        height,
        Rect::new(rect.x, rect.y, t, rect.h),
        color,
    );
    fill_rect(
        buffer,
        width,
        height,
        Rect::new(rect.right() - t, rect.y, t, rect.h),
        color,
    );
}

fn fill_circle(
    buffer: &mut [u32],
    width: usize,
    height: usize,
    cx: i32,
    cy: i32,
    radius: i32,
    color: u32,
) {
    if radius <= 0 {
        return;
    }
    for dy in -radius..=radius {
        for dx in -radius..=radius {
            if dx * dx + dy * dy <= radius * radius {
                let x = cx + dx;
                let y = cy + dy;
                if x < 0 || y < 0 {
                    continue;
                }
                let (x, y) = (x as usize, y as usize);
                if x < width && y < height {
                    buffer[y * width + x] = color;
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_number(
    buffer: &mut [u32],
    width: usize,
    height: usize,
    x: i32,
    y: i32,
    scale: i32,
    value: u32,
    color: u32,
) {
    let mut cx = x;
    for ch in value.to_string().chars() {
        let Some(digit) = ch.to_digit(10) else {
            continue;
        };
        let glyph = DIGITS[digit as usize];
        for (row, bits) in glyph.iter().enumerate() {
            for col in 0..5 {
                if bits & (1 << (4 - col)) != 0 {
                    fill_rect(
                        buffer,
                        width,
                        height,
                        Rect::new(cx + col * scale, y + row as i32 * scale, scale, scale),
                        color,
                    );
                }
            }
        }
        cx += 6 * scale;
    }
}

const DIGITS: [[u8; 7]; 10] = [
    [
        0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110,
    ],
    [
        0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
    ],
    [
        0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b01000, 0b11111,
    ],
    [
        0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110,
    ],
    [
        0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010,
    ],
    [
        0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110,
    ],
    [
        0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110,
    ],
    [
        0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000,
    ],
    [
        0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110,
    ],
    [
        0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100,
    ],
];
