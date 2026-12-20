use winit::event::{ElementState, KeyEvent, MouseButton};
use winit::keyboard::{Key, KeyCode, NamedKey, PhysicalKey};

use crate::draw::{CANVAS_BACKGROUND, Canvas};
use crate::file_io;
use crate::state::{ShapeDrag, State, TextInput, Tool};
use crate::ui::{Layout, TopButton};

pub fn on_cursor_moved(state: &mut State, layout: &Layout, x: f64, y: f64) -> bool {
    state.cursor = (x, y);
    let mut redraw = false;

    if state.dragging_slider {
        let size = layout.size_from_x(x);
        if state.brush_size != size {
            state.brush_size = size;
        }
        redraw = true;
    }
    #[allow(clippy::collapsible_if)]
    if let Some(mut shape) = state.shape {
        if let Some(point) = canvas_point_clamped(layout, x, y) {
            if point != shape.current {
                shape.current = point;
                state.shape = Some(shape);
                if let Some(base) = &state.shape_base {
                    state.canvas.restore_from(base);
                }
                let size = state.brush_size;
                let color = state.color;
                draw_shape(
                    &mut state.canvas,
                    shape.tool,
                    shape.start,
                    shape.current,
                    size,
                    color,
                );
                redraw = true;
            }
        }
    } else if let Some(last) = state.stroke {
        if let Some(point) = canvas_point(layout, x, y) {
            if point != last {
                let color = stroke_color(state);
                let size = state.brush_size;
                state.canvas.stroke_line(last, point, size, color);
                state.stroke = Some(point);
                redraw = true;
            }
        }
    }

    if !layout.canvas.contains(x, y) {
        redraw = true;
    }

    redraw
}

pub fn on_mouse_input(
    state: &mut State,
    layout: &Layout,
    button: MouseButton,
    pressed: bool,
) -> bool {
    if button != MouseButton::Left {
        return false;
    }

    let (x, y) = state.cursor;

    if !pressed {
        let mut changed = state.stroke.is_some() || state.dragging_slider;
        state.stroke = None;
        state.dragging_slider = false;
        if let Some(base) = state.shape_base.take() {
            state.push_snapshot(base);
            state.shape = None;
            changed = true;
        }
        return changed;
    }

    if layout.slider.hit.contains(x, y) {
        state.dragging_slider = true;
        state.brush_size = layout.size_from_x(x);
        return true;
    }

    for &(rect, tool) in &layout.tool_buttons {
        if rect.contains(x, y) {
            if state.tool != tool {
                state.commit_text();
                state.tool = tool;
            }
            return true;
        }
    }

    for &(rect, color) in &layout.swatches {
        if rect.contains(x, y) {
            state.color = color;
            return true;
        }
    }

    for &(rect, kind) in &layout.top_buttons {
        if rect.contains(x, y) {
            return handle_top_button(state, kind);
        }
    }

    let Some(point) = canvas_point(layout, x, y) else {
        return false;
    };

    match state.tool {
        Tool::Pencil | Tool::Eraser => {
            state.push_undo();
            let color = stroke_color(state);
            let size = state.brush_size;
            state.canvas.stamp(point.0, point.1, size, color);
            state.stroke = Some(point);
            true
        }
        Tool::Line | Tool::Rectangle | Tool::Circle => {
            state.shape_base = Some(state.canvas.snapshot());
            let shape = ShapeDrag {
                tool: state.tool,
                start: point,
                current: point,
            };
            state.shape = Some(shape);
            let size = state.brush_size;
            let color = state.color;
            draw_shape(
                &mut state.canvas,
                shape.tool,
                shape.start,
                shape.current,
                size,
                color,
            );
            true
        }
        Tool::Text => {
            state.commit_text();
            state.text_input = Some(TextInput {
                anchor: point,
                text: String::new(),
            });
            true
        }
    }
}

pub fn on_keyboard_input(state: &mut State, event: KeyEvent) -> bool {
    if event.state != ElementState::Pressed {
        return false;
    }

    if state.modifiers.control_key() {
        if let PhysicalKey::Code(code) = event.physical_key {
            match code {
                KeyCode::KeyZ => {
                    if state.text_input.is_some() {
                        return state.cancel_text();
                    }
                    return state.undo();
                }
                KeyCode::KeyS => return save_current(state),
                KeyCode::KeyO => return open_file(state),
                _ => {}
            }
        }
        return false;
    }

    if state.text_input.is_none() {
        return false;
    }

    match &event.logical_key {
        Key::Named(NamedKey::Backspace) => {
            if let Some(input) = state.text_input.as_mut() {
                input.text.pop();
            }
            return true;
        }
        Key::Named(NamedKey::Enter) => return state.commit_text(),
        Key::Named(NamedKey::Escape) => return state.cancel_text(),
        _ => {}
    }

    if let Some(text) = &event.text {
        let mut changed = false;
        if let Some(input) = state.text_input.as_mut() {
            for ch in text.chars() {
                if !ch.is_control() {
                    input.text.push(ch);
                    changed = true;
                }
            }
        }
        return changed;
    }

    false
}

fn handle_top_button(state: &mut State, kind: TopButton) -> bool {
    match kind {
        TopButton::Undo => {
            if state.text_input.is_some() {
                state.cancel_text()
            } else {
                state.undo()
            }
        }
        TopButton::Open => open_file(state),
        TopButton::Save => save_current(state),
        TopButton::Clear => {
            state.cancel_text();
            state.push_undo();
            state.canvas.clear();
            true
        }
    }
}

fn save_current(state: &mut State) -> bool {
    let committed = state.commit_text();
    let result = match state.current_file.clone() {
        Some(path) => file_io::save_to(&state.canvas, &path).map(Some),
        None => file_io::save_dialog(&state.canvas),
    };

    match result {
        Ok(Some(path)) => {
            state.current_file = Some(path);
            true
        }
        Ok(None) => committed,
        Err(err) => {
            show_error(&err);
            committed
        }
    }
}

fn open_file(state: &mut State) -> bool {
    let Some(path) = file_io::open_dialog() else {
        return false;
    };

    match file_io::load_canvas(&path, state.canvas.width, state.canvas.height) {
        Ok(image_canvas) => {
            state.cancel_text();
            state.stroke = None;
            state.shape = None;
            state.shape_base = None;
            state.push_undo();
            state.canvas.clear();
            state.canvas.blit_centered(&image_canvas);
            state.current_file = Some(path);
            true
        }
        Err(err) => {
            show_error(&err);
            false
        }
    }
}

fn show_error(message: &str) {
    log::error!("{message}");
    rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_title("Ошибка")
        .set_description(message)
        .show();
}

fn draw_shape(
    canvas: &mut Canvas,
    tool: Tool,
    a: (i32, i32),
    b: (i32, i32),
    diameter: u32,
    color: u32,
) {
    match tool {
        Tool::Line => canvas.stroke_line(a, b, diameter, color),
        Tool::Rectangle => canvas.stroke_rect(a, b, diameter, color),
        Tool::Circle => canvas.stroke_ellipse(a, b, diameter, color),
        _ => {}
    }
}

fn canvas_point(layout: &Layout, x: f64, y: f64) -> Option<(i32, i32)> {
    let canvas = layout.canvas;
    if canvas.w <= 0 || canvas.h <= 0 {
        return None;
    }

    let lx = x as i32 - canvas.x;
    let ly = y as i32 - canvas.y;
    if lx >= 0 && ly >= 0 && lx < canvas.w && ly < canvas.h {
        Some((lx, ly))
    } else {
        None
    }
}

fn canvas_point_clamped(layout: &Layout, x: f64, y: f64) -> Option<(i32, i32)> {
    let canvas = layout.canvas;
    if canvas.w <= 0 || canvas.h <= 0 {
        return None;
    }

    let lx = (x as i32 - canvas.x).clamp(0, canvas.w - 1);
    let ly = (y as i32 - canvas.y).clamp(0, canvas.h - 1);
    Some((lx, ly))
}

fn stroke_color(state: &State) -> u32 {
    match state.tool {
        Tool::Pencil => state.color,
        Tool::Eraser => CANVAS_BACKGROUND,
        _ => state.color,
    }
}
