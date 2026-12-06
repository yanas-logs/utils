#[derive(Clone, Debug, PartialEq)]
pub enum WidgetKind {
    Knob {
        radius: f32,
        ring_color: u32,
        body_color: u32,
        needle_color: u32,
    },
    Slider {
        width: f32,
        height: f32,
        track_color: u32,
        thumb_color: u32,
        is_vertical: bool,
    },
    Label {
        text: String,
        scale: isize,
        color: u32,
    },
}

#[derive(Clone, Debug)]
pub struct WidgetNode {
    pub id: u32,
    pub param_name: String,
    pub label: String,
    pub x: f32,
    pub y: f32,
    pub kind: WidgetKind,
}

#[derive(Clone, Debug)]
pub struct UiDocument {
    pub doc_name: String,
    pub width: usize,
    pub height: usize,
    pub bg_color: u32,
    pub widgets: Vec<WidgetNode>,
}

impl UiDocument {
    pub fn new(doc_name: &str, width: usize, height: usize) -> Self {
        Self {
            doc_name: doc_name.to_string(),
            width,
            height,
            bg_color: 0x00121215,
            widgets: Vec::new(),
        }
    }
}

fn main() {
    let doc = UiDocument::new("SampleDoc", 640, 320);
    println!("{:?}", doc);
}
