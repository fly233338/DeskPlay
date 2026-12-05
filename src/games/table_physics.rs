use crate::shared::{Icon, Point, Primitive};
use std::sync::Arc;
pub const STEP: f32 = 1.0 / 120.0;
#[derive(Clone, Debug)]
pub struct Ball {
    pub p: Point,
    pub v: Point,
    pub live: bool,
}
impl Ball {
    pub fn new(p: Point) -> Self {
        Self {
            p,
            v: Point::default(),
            live: true,
        }
    }
}
#[derive(Clone, Copy)]
pub struct Bounds {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}
impl Bounds {
    pub fn width(self) -> f32 {
        self.right - self.left
    }
    pub fn height(self) -> f32 {
        self.bottom - self.top
    }
    pub fn edges(self) -> Vec<Primitive> {
        let a = Point::new(self.left, self.top);
        let b = Point::new(self.right, self.top);
        let c = Point::new(self.right, self.bottom);
        let d = Point::new(self.left, self.bottom);
        [(a, b), (b, c), (c, d), (d, a)]
            .into_iter()
            .map(|(from, to)| Primitive::Line {
                from,
                to,
                color: 0xff758583,
                width: 2.0,
            })
            .collect()
    }
}
pub fn speed(p: Point) -> f32 {
    p.x.hypot(p.y)
}
pub fn moving(balls: &[Ball]) -> bool {
    balls.iter().any(|b| b.live && speed(b.v) > 0.0)
}
pub fn travel(ball: &mut Ball, friction: f32) {
    if !ball.live {
        return;
    }
    ball.p.x += ball.v.x * STEP;
    ball.p.y += ball.v.y * STEP;
    let v = speed(ball.v);
    let next = (v - friction * STEP).max(0.0);
    if v > 0.0 {
        ball.v.x *= next / v;
        ball.v.y *= next / v;
    }
}
/// Equal-mass circle impulses; positional separation prevents accumulated overlap.
pub fn collide(balls: &mut [Ball], radius: f32, restitution: f32) -> Vec<(usize, usize)> {
    let mut hits = Vec::new();
    for i in 0..balls.len() {
        for j in i + 1..balls.len() {
            let (left, right) = balls.split_at_mut(j);
            let a = &mut left[i];
            let b = &mut right[0];
            if !a.live || !b.live {
                continue;
            }
            let dx = b.p.x - a.p.x;
            let dy = b.p.y - a.p.y;
            let d = dx.hypot(dy);
            if d >= 2.0 * radius {
                continue;
            }
            let (nx, ny) = if d > 0.001 {
                (dx / d, dy / d)
            } else {
                (1.0, 0.0)
            };
            let shift = (2.0 * radius - d) * 0.5 + 0.001;
            a.p.x -= nx * shift;
            a.p.y -= ny * shift;
            b.p.x += nx * shift;
            b.p.y += ny * shift;
            let approach = (a.v.x - b.v.x) * nx + (a.v.y - b.v.y) * ny;
            if approach > 0.0 {
                let impulse = approach * (1.0 + restitution) * 0.5;
                a.v.x -= impulse * nx;
                a.v.y -= impulse * ny;
                b.v.x += impulse * nx;
                b.v.y += impulse * ny;
                hits.push((i, j));
            }
        }
    }
    hits
}
pub fn cushion(ball: &mut Ball, area: Bounds, r: f32) {
    if ball.p.x < area.left + r {
        ball.p.x = area.left + r;
        ball.v.x = ball.v.x.abs() * 0.82;
    }
    if ball.p.x > area.right - r {
        ball.p.x = area.right - r;
        ball.v.x = -ball.v.x.abs() * 0.82;
    }
    if ball.p.y < area.top + r {
        ball.p.y = area.top + r;
        ball.v.y = ball.v.y.abs() * 0.82;
    }
    if ball.p.y > area.bottom - r {
        ball.p.y = area.bottom - r;
        ball.v.y = -ball.v.y.abs() * 0.82;
    }
}
pub fn sprite(out: &mut Vec<Primitive>, p: Point, r: f32, image: Option<&Arc<Icon>>, color: u32) {
    // Nonzero alpha also gives the whole circular sprite a reliable native hit area.
    out.push(Primitive::Circle {
        center: p,
        radius: r,
        color: 0x01000000,
        width: 0.0,
    });
    if let Some(image) = image {
        out.push(Primitive::Image {
            at: Point::new(p.x - r, p.y - r),
            size: Point::new(2.0 * r, 2.0 * r),
            image: image.clone(),
        });
    } else {
        out.push(Primitive::Circle {
            center: p,
            radius: r * 0.85,
            color: 0xffb8bcc4,
            width: 0.0,
        });
    }
    let mark = Point::new(p.x + r * 0.72, p.y - r * 0.72);
    out.push(Primitive::Circle {
        center: mark,
        radius: r * 0.34 + 1.5,
        color: 0xffdedee3,
        width: 0.0,
    });
    out.push(Primitive::Circle {
        center: mark,
        radius: r * 0.34,
        color,
        width: 0.0,
    });
}
pub fn label(at: Point, text: String) -> Primitive {
    Primitive::Text {
        at,
        text,
        size: 15.0,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn momentum_and_friction() {
        let mut b = vec![
            Ball::new(Point::new(0., 0.)),
            Ball::new(Point::new(19., 0.)),
        ];
        b[0].v.x = 100.;
        assert_eq!(collide(&mut b, 10., 1.), vec![(0, 1)]);
        assert!(b[0].v.x.abs() < 0.01);
        assert_eq!(b[1].v.x, 100.);
        for _ in 0..240 {
            travel(&mut b[1], 100.);
        }
        assert!(!moving(&b));
    }
}
