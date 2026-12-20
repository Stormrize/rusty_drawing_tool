use crate::state::Tool;

const ICON_SIZE: u32 = 36;

pub struct Icon {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u32>,
}

pub struct Icons {
    pencil: Icon,
    eraser: Icon,
    line: Icon,
    rectangle: Icon,
    circle: Icon,
    text: Icon,
}

impl Icons {
    pub fn load() -> Self {
        Self {
            pencil: load_icon(include_bytes!("../assets/pencil_tool.jpeg")),
            eraser: load_icon(include_bytes!("../assets/eraser_tool.jpeg")),
            line: load_icon(include_bytes!("../assets/line_tool.jpeg")),
            rectangle: load_icon(include_bytes!("../assets/rectangle_tool.jpeg")),
            circle: load_icon(include_bytes!("../assets/circle_tool.jpeg")),
            text: load_icon(include_bytes!("../assets/text_tool.jpeg")),
        }
    }

    pub fn for_tool(&self, tool: Tool) -> &Icon {
        match tool {
            Tool::Pencil => &self.pencil,
            Tool::Eraser => &self.eraser,
            Tool::Line => &self.line,
            Tool::Rectangle => &self.rectangle,
            Tool::Circle => &self.circle,
            Tool::Text => &self.text,
        }
    }
}

fn load_icon(bytes: &[u8]) -> Icon {
    let image = image::load_from_memory(bytes).expect("не удалось декодировать иконку инструмента");
    let rgb = image.to_rgb8();
    let resized = image::imageops::resize(
        &rgb,
        ICON_SIZE,
        ICON_SIZE,
        image::imageops::FilterType::Triangle,
    );
    let pixels = resized
        .pixels()
        .map(|p| ((p[0] as u32) << 16) | ((p[1] as u32) << 8) | p[2] as u32)
        .collect();

    Icon {
        width: ICON_SIZE as usize,
        height: ICON_SIZE as usize,
        pixels,
    }
}
