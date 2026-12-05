pub mod language;
pub mod placement;
pub mod random;
pub mod settings;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameKey {
    Left,
    Right,
    Up,
    Down,
    Space,
    Shift,
}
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
    Sprite {
        center: Point,
        size: Point,
        angle: f32,
        opacity: f32,
        image: std::sync::Arc<Icon>,
    },
    Text {
        at: Point,
        text: String,
        size: f32,
    },
}

impl Primitive {
    pub fn bounds(&self, measure_text: impl Fn(&str, f32) -> Point) -> (Point, Point) {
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
            Self::Sprite {
                center,
                size,
                angle,
                ..
            } => {
                let (sin, cos) = angle.sin_cos();
                let x = (size.x * cos.abs() + size.y * sin.abs()) * 0.5;
                let y = (size.x * sin.abs() + size.y * cos.abs()) * 0.5;
                (
                    Point::new(center.x - x, center.y - y),
                    Point::new(center.x + x, center.y + y),
                )
            }
            Self::Text { at, text, size } => {
                let extent = measure_text(text, *size);
                (*at, Point::new(at.x + extent.x, at.y + extent.y))
            }
        }
    }
}
