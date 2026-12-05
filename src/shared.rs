pub mod settings;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

impl Point {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
    pub fn distance(self, other: Self) -> f32 {
        (self.x - other.x).hypot(self.y - other.y)
    }
}

#[derive(Clone)]
pub struct Icon {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u32>,
}

#[derive(Clone, Copy)]
pub struct Dot {
    pub center: Point,
    pub radius: f32,
    pub color: u32,
}

#[derive(Clone)]
pub enum Primitive {
    Image {
        at: Point,
        size: Point,
        image: std::sync::Arc<Icon>,
    },
    Text {
        at: Point,
        text: String,
        size: f32,
    },
}
