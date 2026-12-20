use std::path::PathBuf;

use winit::keyboard::ModifiersState;

use crate::draw::{Canvas, CanvasSnapshot};
use crate::icons::Icons;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tool {
    Pencil,
    Eraser,
    Line,
    Rectangle,
    Circle,
    Text,
}

pub const PALETTE: [u32; 12] = [
    0x00111111, 0x00555555, 0x00FFFFFF, 0x00E53935, 0x00FB8C00, 0x00FDD835, 0x0043A047, 0x0000ACC1,
    0x001E88E5, 0x008E24AA, 0x006D4C41, 0x00EC407A,
];

pub const MIN_BRUSH: u32 = 1;
pub const MAX_BRUSH: u32 = 32;
pub const MAX_UNDO: usize = 16;

pub fn text_scale(brush_size: u32) -> i32 {
    ((brush_size / 2).clamp(1, 8)) as i32
}

#[derive(Clone, Copy, Debug)]
pub struct ShapeDrag {
    pub tool: Tool,
    pub start: (i32, i32),
    pub current: (i32, i32),
}

#[derive(Clone, Debug)]
pub struct TextInput {
    pub anchor: (i32, i32),
    pub text: String,
}

pub struct State {
    pub tool: Tool,
    pub color: u32,
    pub brush_size: u32,
    pub canvas: Canvas,
    pub cursor: (f64, f64),
    pub stroke: Option<(i32, i32)>,
    pub dragging_slider: bool,
    pub shape: Option<ShapeDrag>,
    pub shape_base: Option<CanvasSnapshot>,
    pub text_input: Option<TextInput>,
    pub history: Vec<CanvasSnapshot>,
    pub current_file: Option<PathBuf>,
    pub modifiers: ModifiersState,
    pub icons: Icons,
}

impl Default for State {
    fn default() -> Self {
        Self {
            tool: Tool::Pencil,
            color: PALETTE[0],
            brush_size: 4,
            canvas: Canvas::new(),
            cursor: (0.0, 0.0),
            stroke: None,
            dragging_slider: false,
            shape: None,
            shape_base: None,
            text_input: None,
            history: Vec::new(),
            current_file: None,
            modifiers: ModifiersState::empty(),
            icons: Icons::load(),
        }
    }
}

impl State {
    pub fn push_snapshot(&mut self, snapshot: CanvasSnapshot) {
        self.history.push(snapshot);
        if self.history.len() > MAX_UNDO {
            self.history.remove(0);
        }
    }

    pub fn push_undo(&mut self) {
        let snapshot = self.canvas.snapshot();
        self.push_snapshot(snapshot);
    }

    pub fn undo(&mut self) -> bool {
        let Some(snapshot) = self.history.pop() else {
            return false;
        };
        self.canvas.restore(snapshot);
        true
    }

    pub fn commit_text(&mut self) -> bool {
        let Some(input) = self.text_input.take() else {
            return false;
        };
        if input.text.is_empty() {
            return false;
        }
        self.push_undo();
        let scale = text_scale(self.brush_size);
        let color = self.color;
        self.canvas
            .draw_text(input.anchor, &input.text, scale, color);
        true
    }

    pub fn cancel_text(&mut self) -> bool {
        self.text_input.take().is_some()
    }
}
