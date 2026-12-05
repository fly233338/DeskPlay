use super::table_physics::*;
use crate::shared::{Icon, Point, Primitive};
use std::sync::Arc;
const COLORS: [u32; 8] = [
    0xfff4f4f5, 0xffdf424c, 0xffeccb48, 0xff51a876, 0xff966440, 0xff498bda, 0xffe78bba, 0xff17171d,
];
const NAMES: [&str; 8] = [
    "White", "Red", "Yellow", "Green", "Brown", "Blue", "Pink", "Black",
];
#[derive(Clone, Copy, Debug, PartialEq)]
enum Target {
    Red,
    Color,
    Clearing(u8),
    Done,
}
#[derive(Clone)]
struct Snapshot {
    balls: Vec<Ball>,
    score: i32,
    target: Target,
}
pub struct Game {
    pub balls: Vec<Ball>,
    pub score: i32,
    pub area: Bounds,
    pub radius: f32,
    dimensions: (f32, f32),
    spots: Vec<Point>,
    target: Target,
    selected: u8,
    aiming: bool,
    start: Point,
    pointer: Point,
    accumulator: f32,
    snapshot: Option<Snapshot>,
    first: Option<u8>,
    potted: Vec<usize>,
    message: String,
}
impl Game {
    pub fn new(w: f32, h: f32) -> Self {
        let width = (w - 80.0).min((h - 110.0) * 2.0).max(160.0);
        let height = width * 0.5;
        let area = Bounds {
            left: (w - width) * 0.5,
            top: (h - height) * 0.5 + 12.0,
            right: (w + width) * 0.5,
            bottom: (h + height) * 0.5 + 12.0,
        };
        let r = (width / 64.0).clamp(4.0, 20.0);
        let pos = |x: f32, y: f32| Point::new(area.left + width * x, area.top + height * y);
        let mut spots = vec![pos(0.18, 0.64)];
        for row in 0..5 {
            for col in 0..=row {
                spots.push(Point::new(
                    area.left + width * 0.72 + row as f32 * r * 1.76,
                    area.top + height * 0.5 + (col as f32 - row as f32 * 0.5) * r * 2.04,
                ));
            }
        }
        spots.extend([
            pos(0.2, 0.73),
            pos(0.2, 0.27),
            pos(0.2, 0.5),
            pos(0.5, 0.5),
            pos(0.72, 0.5),
        ]);
        spots[20].x -= r * 2.1;
        spots.push(pos(0.92, 0.5));
        let balls = spots.iter().map(|&p| Ball::new(p)).collect();
        Self {
            balls,
            spots,
            score: 0,
            area,
            radius: r,
            dimensions: (w, h),
            target: Target::Red,
            selected: 7,
            aiming: false,
            start: Point::default(),
            pointer: Point::default(),
            accumulator: 0.0,
            snapshot: None,
            first: None,
            potted: vec![],
            message: String::new(),
        }
    }
    fn value(index: usize) -> u8 {
        if index == 0 {
            0
        } else if index <= 15 {
            1
        } else {
            (index - 14) as u8
        }
    }
    fn wanted(&self) -> u8 {
        match self.target {
            Target::Red => 1,
            Target::Color => self.selected,
            Target::Clearing(v) => v,
            Target::Done => 0,
        }
    }
    pub fn moving(&self) -> bool {
        self.snapshot.is_some()
    }
    pub fn dimensions(&self) -> (f32, f32) {
        self.dimensions
    }
    pub fn resize(&mut self, w: f32, h: f32) {
        if self.dimensions != (w, h) {
            let score = self.score;
            *self = Self::new(w, h);
            self.score = score;
        }
    }
    pub fn restart(&mut self) {
        *self = Self::new(self.dimensions.0, self.dimensions.1);
    }
    pub fn hide(&mut self) {
        self.cancel();
        if let Some(s) = self.snapshot.take() {
            self.balls = s.balls;
            self.score = s.score;
            self.target = s.target;
        }
        self.accumulator = 0.0;
    }
    pub fn cancel(&mut self) -> bool {
        let was = self.aiming;
        self.aiming = false;
        was
    }
    pub fn begin(&mut self, p: Point) -> bool {
        if self.moving() || self.target == Target::Done {
            return false;
        }
        if self.target == Target::Color {
            for i in 16..22 {
                if p.distance(self.balls[i].p) <= self.radius {
                    self.selected = Self::value(i);
                    return false;
                }
            }
        }
        if p.distance(self.balls[0].p) > self.radius {
            return false;
        }
        self.start = p;
        self.pointer = p;
        self.aiming = true;
        true
    }
    pub fn aim(&mut self, p: Point) -> bool {
        if self.aiming {
            self.pointer = p;
            true
        } else {
            false
        }
    }
    fn velocity(&self) -> Point {
        let dx = self.start.x - self.pointer.x;
        let dy = self.start.y - self.pointer.y;
        let factor = 5.0 * (140.0 / dx.hypot(dy).max(140.0));
        Point::new(dx * factor, dy * factor)
    }
    pub fn release(&mut self) {
        if !self.aiming {
            return;
        }
        self.aiming = false;
        if self.start.distance(self.pointer) < 4.0 {
            return;
        }
        self.snapshot = Some(Snapshot {
            balls: self.balls.clone(),
            score: self.score,
            target: self.target,
        });
        self.first = None;
        self.potted.clear();
        self.message.clear();
        self.accumulator = 0.0;
        self.balls[0].v = self.velocity();
    }
    fn pockets(&self) -> [Point; 6] {
        let a = self.area;
        let mid = (a.left + a.right) * 0.5;
        [
            Point::new(a.left, a.top),
            Point::new(mid, a.top),
            Point::new(a.right, a.top),
            Point::new(a.left, a.bottom),
            Point::new(mid, a.bottom),
            Point::new(a.right, a.bottom),
        ]
    }
    pub fn update(&mut self, elapsed: f32) {
        if !self.moving() {
            return;
        }
        if elapsed > 0.25 {
            self.accumulator = 0.0;
            return;
        }
        self.accumulator += elapsed.max(0.0);
        while self.accumulator >= STEP {
            self.accumulator -= STEP;
            let pockets = self.pockets();
            for (i, b) in self.balls.iter_mut().enumerate() {
                if !b.live {
                    continue;
                }
                travel(b, 95.0);
                if pockets.iter().any(|p| b.p.distance(*p) < self.radius * 1.9) {
                    b.live = false;
                    b.v = Point::default();
                    self.potted.push(i);
                } else {
                    cushion(b, self.area, self.radius);
                }
            }
            for (a, b) in collide(&mut self.balls, self.radius, 0.96) {
                if a == 0 && self.first.is_none() {
                    self.first = Some(Self::value(b));
                }
            }
            if !moving(&self.balls) {
                self.settle();
                break;
            }
        }
    }
    fn vacant(&self, p: Point, index: usize) -> bool {
        self.balls
            .iter()
            .enumerate()
            .all(|(i, b)| i == index || !b.live || p.distance(b.p) > self.radius * 2.01)
    }
    fn respot(&mut self, index: usize) {
        let mut candidates = vec![self.spots[index]];
        if index > 0 {
            candidates.extend((16..22).rev().map(|i| self.spots[i]));
        }
        // Search the original spot's vertical line first, then a bounded table grid.
        let step = self.radius * 2.05;
        for n in 1..=(self.area.height() / step) as usize {
            for sign in [-1.0, 1.0] {
                let p = Point::new(
                    self.spots[index].x,
                    self.spots[index].y + sign * n as f32 * step,
                );
                if p.y >= self.area.top + self.radius && p.y <= self.area.bottom - self.radius {
                    candidates.push(p);
                }
            }
        }
        let right = if index == 0 {
            self.area.left + self.area.width() * 0.2
        } else {
            self.area.right - self.radius
        };
        let mut y = self.area.top + self.radius;
        while y <= self.area.bottom - self.radius {
            let mut x = self.area.left + self.radius;
            while x <= right {
                candidates.push(Point::new(x, y));
                x += step;
            }
            y += step;
        }
        if let Some(p) = candidates.into_iter().find(|&p| self.vacant(p, index)) {
            self.balls[index] = Ball::new(p);
        }
    }
    fn settle(&mut self) {
        let wanted = self.wanted();
        let mut foul = self.first != Some(wanted);
        let mut penalty = 4.max(wanted).max(self.first.unwrap_or(0));
        let mut points = 0;
        for &i in &self.potted {
            let v = Self::value(i);
            if v != wanted {
                foul = true;
                penalty = penalty.max(v);
            } else {
                points += v as i32;
            }
        }
        if foul {
            self.score -= penalty as i32;
            self.message = format!("Foul  -{penalty}");
        } else {
            self.score += points;
            self.message = if points > 0 {
                format!("+{points}")
            } else {
                String::new()
            };
        }
        let potted = self.potted.clone();
        for i in potted {
            if i == 0 || (i >= 16 && (foul || !matches!(self.target, Target::Clearing(_)))) {
                self.respot(i);
            }
        }
        let reds = self.balls[1..16].iter().any(|b| b.live);
        self.target = if foul || points == 0 {
            if reds {
                Target::Red
            } else {
                match self.target {
                    Target::Clearing(v) => Target::Clearing(v),
                    _ => Target::Clearing(2),
                }
            }
        } else {
            match self.target {
                Target::Red => Target::Color,
                Target::Color => {
                    if reds {
                        Target::Red
                    } else {
                        Target::Clearing(2)
                    }
                }
                Target::Clearing(7) => Target::Done,
                Target::Clearing(v) => Target::Clearing(v + 1),
                Target::Done => Target::Done,
            }
        };
        self.selected = 7;
        self.snapshot = None;
    }
    pub fn scenery(&self) -> Vec<Primitive> {
        let mut out = self.area.edges();
        for p in self.pockets() {
            out.push(Primitive::Circle {
                center: p,
                radius: self.radius * 2.0,
                color: 0xff111116,
                width: 0.0,
            });
            out.push(Primitive::Circle {
                center: p,
                radius: self.radius * 2.0,
                color: 0xff8f949b,
                width: 1.5,
            });
        }
        let x = self.area.left + self.area.width() * 0.2;
        out.push(Primitive::Line {
            from: Point::new(x, self.area.top),
            to: Point::new(x, self.area.bottom),
            color: 0xff64716f,
            width: 1.0,
        });
        let target = if self.target == Target::Done {
            "Finished · R to restart".to_string()
        } else {
            format!(
                "{}{}",
                NAMES[self.wanted() as usize],
                if self.target == Target::Color {
                    " · Click a colour"
                } else {
                    ""
                }
            )
        };
        out.push(label(
            Point::new(self.area.left + self.radius * 2.5, self.area.top - 45.0),
            format!("{}    {}    {}", self.score, target, self.message),
        ));
        out
    }
    pub fn objects(&self, icons: &[Arc<Icon>]) -> Vec<Primitive> {
        let mut out = Vec::new();
        for (i, b) in self.balls.iter().enumerate() {
            if b.live {
                sprite(
                    &mut out,
                    b.p,
                    self.radius,
                    if icons.is_empty() {
                        None
                    } else {
                        Some(&icons[i % icons.len()])
                    },
                    COLORS[Self::value(i) as usize],
                );
            }
        }
        if self.aiming {
            let v = self.velocity();
            let length = speed(v);
            if length > 0.0 {
                let start = self.balls[0].p;
                let mut end = start;
                for n in 1..=160 {
                    let p = Point::new(
                        start.x + v.x / length * n as f32,
                        start.y + v.y / length * n as f32,
                    );
                    if p.x < self.area.left + self.radius
                        || p.x > self.area.right - self.radius
                        || p.y < self.area.top + self.radius
                        || p.y > self.area.bottom - self.radius
                        || self.balls[1..]
                            .iter()
                            .any(|b| b.live && b.p.distance(p) < 2.0 * self.radius)
                    {
                        break;
                    }
                    end = p;
                }
                out.push(Primitive::Line {
                    from: start,
                    to: end,
                    color: 0xffe5e7eb,
                    width: 1.5,
                });
            }
        }
        out
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rack_and_rollback() {
        let mut g = Game::new(1280., 720.);
        assert_eq!(g.balls.len(), 22);
        for i in 0..22 {
            for j in i + 1..22 {
                assert!(g.balls[i].p.distance(g.balls[j].p) > g.radius * 2.0);
            }
        }
        let original = g.balls[0].p;
        assert!(g.begin(original));
        g.aim(Point::new(original.x - 80., original.y));
        g.release();
        g.update(0.1);
        g.hide();
        assert_eq!(g.balls[0].p, original);
        assert!(!g.moving());
    }
    #[test]
    fn scoring_fouls_and_clearance() {
        let mut g = Game::new(1280., 720.);
        g.first = Some(1);
        g.potted = vec![1, 2];
        g.balls[1].live = false;
        g.balls[2].live = false;
        g.settle();
        assert_eq!(g.score, 2);
        assert_eq!(g.target, Target::Color);
        g.first = Some(7);
        g.potted = vec![21];
        g.balls[21].live = false;
        g.settle();
        assert_eq!(g.score, 9);
        assert!(g.balls[21].live);
        assert_eq!(g.target, Target::Red);
        g.first = Some(7);
        g.potted = vec![0, 21];
        g.balls[0].live = false;
        g.balls[21].live = false;
        g.settle();
        assert_eq!(g.score, 2);
        assert!(g.balls[0].live && g.balls[21].live);
        for b in &mut g.balls[1..16] {
            b.live = false;
        }
        g.target = Target::Clearing(2);
        for v in 2..=7 {
            g.first = Some(v);
            g.potted = vec![v as usize + 14];
            g.balls[v as usize + 14].live = false;
            g.settle();
        }
        assert_eq!(g.target, Target::Done);
        assert_eq!(g.score, 29);
    }
    #[test]
    fn pockets_and_rest() {
        let mut g = Game::new(1280., 720.);
        g.snapshot = Some(Snapshot {
            balls: g.balls.clone(),
            score: 0,
            target: Target::Red,
        });
        g.first = Some(1);
        g.balls[1].p = g.pockets()[0];
        g.balls[1].v = Point::new(-20., 0.);
        g.update(STEP);
        assert!(!g.balls[1].live);
        assert_eq!(g.score, 1);
        assert!(!g.moving());
    }
}
