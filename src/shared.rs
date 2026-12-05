pub mod placement;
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
    Circle {
        center: Point,
        radius: f32,
        color: u32,
        width: f32,
    },
    Line {
        from: Point,
        to: Point,
        color: u32,
        width: f32,
    },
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

impl Primitive {
    pub fn bounds(&self) -> (Point, Point) {
        match self {
            Self::Circle { center, radius, .. } => (
                Point::new(center.x - radius, center.y - radius),
                Point::new(center.x + radius, center.y + radius),
            ),
            Self::Line {
                from, to, width, ..
            } => (
                Point::new(from.x.min(to.x) - width, from.y.min(to.y) - width),
                Point::new(from.x.max(to.x) + width, from.y.max(to.y) + width),
            ),
            Self::Image { at, size, .. } => (*at, Point::new(at.x + size.x, at.y + size.y)),
            Self::Text { at, text, size } => (
                *at,
                Point::new(at.x + text.len() as f32 * size, at.y + size * 1.5),
            ),
        }
    }
}
