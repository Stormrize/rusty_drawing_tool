mod draw;
mod events;
mod file_io;
mod icons;
mod state;
mod ui;

use std::num::NonZeroU32;
use std::sync::Arc;

use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};

use state::State;

#[derive(Default)]
struct App {
    context: Option<softbuffer::Context<Arc<Window>>>,
    surface: Option<softbuffer::Surface<Arc<Window>, Arc<Window>>>,
    state: State,
}

impl App {
    fn window_size(&self) -> Option<(u32, u32)> {
        let surface = self.surface.as_ref()?;
        let size = surface.window().inner_size();
        Some((size.width, size.height))
    }

    fn request_redraw(&self) {
        if let Some(surface) = &self.surface {
            surface.window().request_redraw();
        }
    }

    fn redraw(&mut self) {
        let Some(surface) = &mut self.surface else {
            return;
        };

        let size = surface.window().inner_size();
        let (w, h) = (size.width, size.height);
        let (Some(w_nz), Some(h_nz)) = (NonZeroU32::new(w), NonZeroU32::new(h)) else {
            return;
        };

        if surface.resize(w_nz, h_nz).is_err() {
            return;
        }
        let Ok(mut buffer) = surface.buffer_mut() else {
            return;
        };

        let layout = ui::Layout::compute(w, h);
        self.state.canvas.resize(
            layout.canvas.w.max(0) as usize,
            layout.canvas.h.max(0) as usize,
        );

        ui::render(&mut buffer, w as usize, h as usize, &self.state);
        let _ = buffer.present();
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let window_attr = Window::default_attributes()
            .with_title("Mini Paint")
            .with_inner_size(LogicalSize::new(900, 600));
        let window = Arc::new(
            event_loop
                .create_window(window_attr)
                .expect("could not make a window"),
        );

        let context = softbuffer::Context::new(window.clone()).expect("could not make context");
        let surface =
            softbuffer::Surface::new(&context, window.clone()).expect("could not make surface");

        self.context = Some(context);
        self.surface = Some(surface);
        window.request_redraw();
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::Resized(_) => {
                self.request_redraw();
            }
            WindowEvent::ModifiersChanged(modifiers) => {
                self.state.modifiers = modifiers.state();
            }
            WindowEvent::CursorMoved { position, .. } => {
                if let Some((w, h)) = self.window_size() {
                    let layout = ui::Layout::compute(w, h);
                    if events::on_cursor_moved(&mut self.state, &layout, position.x, position.y) {
                        self.request_redraw();
                    }
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                if let Some((w, h)) = self.window_size() {
                    let layout = ui::Layout::compute(w, h);
                    let pressed = state == ElementState::Pressed;
                    if events::on_mouse_input(&mut self.state, &layout, button, pressed) {
                        self.request_redraw();
                    }
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if events::on_keyboard_input(&mut self.state, event) {
                    self.request_redraw();
                }
            }
            WindowEvent::RedrawRequested => {
                self.redraw();
            }
            _ => {}
        }
    }
}

fn main() {
    env_logger::init();
    let event_loop = EventLoop::new().expect("could not make an event loop");
    event_loop.set_control_flow(ControlFlow::Wait);
    let mut app = App::default();
    event_loop.run_app(&mut app).expect("couldnt run app");
}
