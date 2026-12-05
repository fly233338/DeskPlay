use crate::shared::language::{Language, Text};
use crate::shared::{Icon, Point, Primitive};
use std::sync::Arc;
const STEP: f32 = 1.0 / 240.0;
#[derive(Clone)]
struct Body {
    p: Point,
    v: Point,
    r: f32,
    mass: f32,
    down: bool,
    live: bool,
    angle: f32,
    spin: f32,
}
impl Body {
    fn new(p: Point, r: f32, mass: f32) -> Self {
        Self {
            p,
            v: Point::default(),
            r,
            mass,
            down: false,
            live: true,
            angle: 0.0,
            spin: 0.0,
        }
    }
}
pub struct Game {
    width: f32,
    height: f32,
    bodies: Vec<Body>,
    saved: Vec<Body>,
    drag: Option<Point>,
    pub score: u32,
    pub round: u32,
    attempt: u32,
    rolling: bool,
    time: f32,
    accumulator: f32,
    feedback: Option<Text>,
}
impl Game {
    pub fn new(width: f32, height: f32) -> Self {
        let mut g = Self {
            width,
            height,
            bodies: vec![],
            saved: vec![],
            drag: None,
            score: 0,
            round: 0,
            attempt: 0,
            rolling: false,
            time: 0.0,
            accumulator: 0.0,
            feedback: None,
        };
        g.rack();
        g
    }
    fn scale(&self) -> f32 {
        (self.height / 720.0)
            .min(self.width / 700.0)
            .clamp(0.2, 1.5)
    }
    fn lane(&self) -> (f32, f32, f32, f32) {
        let s = self.scale();
        (
            self.width * 0.5 - 170.0 * s,
            self.width * 0.5 + 170.0 * s,
            65.0 * s,
            self.height - 60.0 * s,
        )
    }
    fn ball(&self) -> Body {
        let (_, _, _, bottom) = self.lane();
        Body::new(
            Point::new(self.width * 0.5, bottom - 25.0 * self.scale()),
            19.0 * self.scale(),
            5.0,
        )
    }
    fn pattern(&self) -> (Text, Vec<(f32, f32)>) {
        let triangle = |wide: f32| {
            (0..4)
                .flat_map(move |row| {
                    (0..=row)
                        .map(move |col| ((col as f32 - row as f32 * 0.5) * wide, (3 - row) as f32))
                })
                .collect()
        };
        match self.round.min(9) {
            0 => (Text::PatternTriangle, triangle(1.0)),
            1 => (Text::PatternWide, triangle(1.8)),
            2 => (
                Text::PatternDiamond,
                vec![
                    (0., 0.),
                    (-1., 1.),
                    (1., 1.),
                    (-1.5, 2.),
                    (-0.5, 2.),
                    (0.5, 2.),
                    (1.5, 2.),
                    (-1., 3.),
                    (1., 3.),
                    (0., 4.),
                ],
            ),
            3 => (
                Text::PatternDiagonal,
                (0..5)
                    .flat_map(|i| [-0.6, 0.6].map(move |x| (-2.0 + i as f32 * 0.8 + x, i as f32)))
                    .collect(),
            ),
            4 => (
                Text::PatternZigzag,
                (0..5)
                    .flat_map(|i| {
                        [-0.6, 0.6]
                            .map(move |x| (x + if i % 2 == 0 { -1.2 } else { 1.2 }, i as f32))
                    })
                    .collect(),
            ),
            5 => (
                Text::PatternV,
                (0..5)
                    .flat_map(|i| {
                        [-1.0, 1.0].map(move |side| (side * (0.55 + i as f32 * 0.5), i as f32))
                    })
                    .collect(),
            ),
            6 => (
                Text::PatternColumns,
                (0..5)
                    .flat_map(|i| [-1.6, 1.6].map(move |x| (x, i as f32)))
                    .collect(),
            ),
            7 => (
                Text::PatternSplit,
                [-1.9, 1.9]
                    .into_iter()
                    .flat_map(|x| {
                        [
                            (x, 0.),
                            (x - 0.6, 1.),
                            (x + 0.6, 1.),
                            (x - 0.6, 2.),
                            (x + 0.6, 2.),
                        ]
                    })
                    .collect(),
            ),
            8 => (
                Text::PatternDepth,
                vec![
                    (-1., 0.),
                    (0., 0.),
                    (1., 0.),
                    (-1., 1.),
                    (0., 1.),
                    (1., 1.),
                    (-1.5, 3.5),
                    (-0.5, 3.5),
                    (0.5, 3.5),
                    (1.5, 3.5),
                ],
            ),
            _ => (
                Text::PatternAsymmetric,
                vec![
                    (-2.5, 0.),
                    (-1.5, 0.),
                    (-2.5, 1.),
                    (-1.5, 1.),
                    (1., 2.),
                    (2., 2.),
                    (3., 2.),
                    (1., 3.),
                    (2., 3.),
                    (3., 3.),
                ],
            ),
        }
    }
    fn rack(&mut self) {
        let s = self.scale();
        let (_, _, top, _) = self.lane();
        self.bodies = vec![self.ball()];
        for (x, y) in self.pattern().1 {
            self.bodies.push(Body::new(
                Point::new(self.width * 0.5 + x * 36.0 * s, top + (60.0 + y * 36.0) * s),
                13.0 * s,
                1.0,
            ));
        }
        self.saved = self.bodies.clone();
    }
    pub fn begin(&mut self, p: Point) -> bool {
        if self.round >= 10 || self.rolling || p.distance(self.bodies[0].p) > self.bodies[0].r + 8.0
        {
            return false;
        }
        self.feedback = None;
        self.drag = Some(p);
        true
    }
    pub fn aim(&mut self, p: Point) -> bool {
        if self.drag.is_some() {
            self.drag = Some(p);
            true
        } else {
            false
        }
    }
    pub fn release(&mut self) {
        let Some(p) = self.drag.take() else {
            return;
        };
        let b = &self.bodies[0];
        let dx = b.p.x - p.x;
        let dy = b.p.y - p.y;
        let d = dx.hypot(dy);
        let s = self.scale();
        if d < 8.0 * s || dy >= -2.0 * s {
            return;
        }
        let speed = (d * 8.0).min(1200.0 * s);
        self.saved = self.bodies.clone();
        self.bodies[0].v = Point::new(dx / d * speed, dy / d * speed);
        self.rolling = true;
        self.time = 0.0;
        self.accumulator = 0.0;
    }
    pub fn cancel(&mut self) -> bool {
        self.drag.take().is_some()
    }
    pub fn hide(&mut self) {
        self.cancel();
        if self.rolling {
            self.bodies = self.saved.clone();
        }
        self.rolling = false;
        self.accumulator = 0.0;
    }
    pub fn needs_tick(&self) -> bool {
        self.rolling
    }
    fn collide(a: &mut Body, b: &mut Body, threshold: f32) {
        if !a.live || !b.live {
            return;
        }
        let dx = b.p.x - a.p.x;
        let dy = b.p.y - a.p.y;
        let d = dx.hypot(dy);
        if d >= a.r + b.r {
            return;
        }
        let (nx, ny) = if d > 0.001 {
            (dx / d, dy / d)
        } else {
            (1.0, 0.0)
        };
        let ia = 1.0 / a.mass;
        let ib = 1.0 / b.mass;
        let overlap = a.r + b.r - d + 0.01;
        a.p.x -= nx * overlap * ia / (ia + ib);
        a.p.y -= ny * overlap * ia / (ia + ib);
        b.p.x += nx * overlap * ib / (ia + ib);
        b.p.y += ny * overlap * ib / (ia + ib);
        let approach = (a.v.x - b.v.x) * nx + (a.v.y - b.v.y) * ny;
        if approach <= 0.0 {
            return;
        }
        let impulse = 1.55 * approach / (ia + ib);
        a.v.x -= impulse * ia * nx;
        a.v.y -= impulse * ia * ny;
        b.v.x += impulse * ib * nx;
        b.v.y += impulse * ib * ny;
        for (body, sign) in [(a, -1.0), (b, 1.0)] {
            if body.mass < 2.0 && impulse > threshold {
                body.down = true;
                body.spin += sign * (impulse * 0.025).clamp(1.0, 12.0);
            }
        }
    }
    fn settle(&mut self) {
        self.score += self
            .bodies
            .iter()
            .skip(1)
            .filter(|b| b.live && b.down)
            .count() as u32;
        for b in self.bodies.iter_mut().skip(1) {
            if b.down {
                b.live = false;
            }
            b.v = Point::default();
            b.spin = 0.0;
        }
        self.feedback = if self.bodies.iter().skip(1).all(|b| !b.live) {
            Some(if self.attempt == 0 {
                Text::Strike
            } else {
                Text::Spare
            })
        } else {
            None
        };
        self.rolling = false;
        self.attempt += 1;
        if self.attempt == 2 || self.bodies.iter().skip(1).all(|b| !b.live) {
            self.round += 1;
            self.attempt = 0;
            if self.round < 10 {
                self.rack();
            }
        }
        self.bodies[0] = self.ball();
        self.saved = self.bodies.clone();
    }
    pub fn update(&mut self, dt: f32) {
        if !self.rolling {
            return;
        }
        self.accumulator += dt.clamp(0.0, 0.05);
        let s = self.scale();
        let (left, right, top, bottom) = self.lane();
        while self.accumulator >= STEP && self.rolling {
            self.accumulator -= STEP;
            self.time += STEP;
            for (i, b) in self.bodies.iter_mut().enumerate() {
                if !b.live {
                    continue;
                }
                b.p.x += b.v.x * STEP;
                b.p.y += b.v.y * STEP;
                b.angle += b.spin * STEP;
                b.spin *= 1.0 - 2.0 * STEP;
                let speed = b.v.x.hypot(b.v.y);
                let next = (speed
                    - if i == 0 {
                        65.0 * s * STEP
                    } else {
                        160.0 * s * STEP
                    })
                .max(0.0);
                if speed > 0.0 {
                    b.v.x *= next / speed;
                    b.v.y *= next / speed;
                }
                if i == 0 {
                    if b.p.x - b.r < left || b.p.x + b.r > right || b.p.y + b.r < top {
                        b.live = false;
                        b.v = Point::default();
                    }
                } else if b.p.x < left || b.p.x > right || b.p.y < top || b.p.y > bottom {
                    b.down = true;
                    b.v.x *= 0.8;
                    b.v.y *= 0.8;
                    b.p.x = b.p.x.clamp(left - 30.0 * s, right + 30.0 * s);
                    b.p.y = b.p.y.clamp(top - 20.0 * s, bottom);
                }
            }
            for i in 0..self.bodies.len() {
                for j in i + 1..self.bodies.len() {
                    let (a, b) = self.bodies.split_at_mut(j);
                    Self::collide(&mut a[i], &mut b[0], 70.0 * s);
                }
            }
            if self.time > 0.4
                && (self.time > 8.0
                    || self
                        .bodies
                        .iter()
                        .all(|b| !b.live || (b.v.x.hypot(b.v.y) < 3.0 * s && b.spin.abs() < 0.15)))
            {
                self.settle();
            }
        }
    }
    pub fn restart(&mut self) {
        *self = Self::new(self.width, self.height);
    }
    pub fn resize(&mut self, w: f32, h: f32) {
        if self.dimensions() != (w, h) {
            *self = Self::new(w, h);
        }
    }
    pub fn dimensions(&self) -> (f32, f32) {
        (self.width, self.height)
    }
    pub fn scenery(&self, _language: Language) -> Vec<Primitive> {
        vec![]
    }
    pub fn objects(&self, icons: &[Arc<Icon>], language: Language) -> Vec<Primitive> {
        let mut out = vec![];
        for (i, b) in self.bodies.iter().enumerate() {
            if !b.live || (i == 0 && self.round == 10) {
                continue;
            }
            out.push(Primitive::Circle {
                center: b.p,
                radius: b.r,
                color: if i == 0 { 0xff779fe5 } else { 0x01000000 },
                width: 0.0,
            });
            if i > 0 {
                if let Some(image) = icons.get((i - 1) % icons.len().max(1)) {
                    out.push(Primitive::Sprite {
                        center: b.p,
                        size: Point::new(b.r * 2.0, if b.down { b.r * 1.2 } else { b.r * 2.0 }),
                        angle: b.angle,
                        opacity: 1.0,
                        image: image.clone(),
                    });
                } else {
                    out.push(Primitive::Circle {
                        center: b.p,
                        radius: b.r * 0.85,
                        color: if b.down { 0xffe8ae79 } else { 0xffe3e5e9 },
                        width: 0.0,
                    });
                }
                if b.down {
                    out.push(Primitive::Line {
                        from: Point::new(b.p.x - b.r * b.angle.cos(), b.p.y - b.r * b.angle.sin()),
                        to: Point::new(b.p.x + b.r * b.angle.cos(), b.p.y + b.r * b.angle.sin()),
                        color: 0xffe8ae79,
                        width: 2.0,
                    });
                }
            }
        }
        if let Some(p) = self.drag {
            let b = &self.bodies[0];
            let dx = b.p.x - p.x;
            let dy = b.p.y - p.y;
            let d = dx.hypot(dy).max(1.0);
            let length = d.min(150.0 * self.scale());
            out.push(Primitive::Line {
                from: b.p,
                to: Point::new(b.p.x + dx / d * length, b.p.y + dy / d * length),
                color: 0xffa6c4f0,
                width: 2.0,
            });
        }
        out.push(Primitive::Text {
            at: Point::new(64.0, 18.0),
            text: if self.round >= 10 {
                language.format(Text::BowlingFinished, &[&self.score])
            } else {
                language.format(
                    Text::BowlingProgress,
                    &[&(self.round + 1), &(self.attempt + 1), &self.score],
                )
            },
            size: 16.0,
        });
        out.push(Primitive::Text {
            at: Point::new(64.0, 44.0),
            text: format!(
                "{} · {}",
                language.text(Text::BowlingControls),
                language.text(Text::Escape)
            ),
            size: 14.0,
        });
        out.push(Primitive::Text {
            at: Point::new(64.0, 72.0),
            text: format!(
                "{}{}",
                language.text(self.pattern().0),
                self.feedback
                    .map_or(String::new(), |key| format!(" · {}", language.text(key)))
            ),
            size: 15.0,
        });
        out
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ten_distinct_racks_fit_and_glancing_hits_do_not_topple() {
        let mut g = Game::new(1280.0, 720.0);
        let mut patterns = vec![];
        for round in 0..10 {
            g.round = round;
            g.rack();
            let positions = g.bodies[1..].iter().map(|b| b.p).collect::<Vec<_>>();
            assert!(!patterns.contains(&positions));
            patterns.push(positions);
            assert_eq!(g.bodies.len(), 11);
            let (l, r, t, b) = g.lane();
            for (i, pin) in g.bodies.iter().enumerate().skip(1) {
                assert!(
                    pin.p.x - pin.r > l
                        && pin.p.x + pin.r < r
                        && pin.p.y - pin.r > t
                        && pin.p.y + pin.r < b
                );
                for other in g.bodies.iter().skip(i + 1) {
                    assert!(pin.p.distance(other.p) > pin.r + other.r);
                }
            }
        }
        let mut a = Body::new(Point::default(), 19.0, 5.0);
        let mut b = Body::new(Point::new(30.0, 0.0), 13.0, 1.0);
        a.v = Point::new(40.0, 400.0);
        Game::collide(&mut a, &mut b, 70.0);
        assert!(!b.down);
    }
    #[test]
    fn ten_strikes_and_spares() {
        for spare in [false, true] {
            let mut g = Game::new(1280.0, 720.0);
            for _ in 0..10 {
                if spare {
                    g.bodies[1].down = true;
                    g.settle();
                    assert_eq!(g.attempt, 1);
                }
                for b in g.bodies.iter_mut().skip(1) {
                    if b.live {
                        b.down = true;
                    }
                }
                g.settle();
            }
            assert_eq!(g.score, 100);
            assert_eq!(g.round, 10);
            assert!(!g.needs_tick());
        }
    }
    #[test]
    fn impulse_and_rollback() {
        let mut a = Body::new(Point::new(0.0, 0.0), 19.0, 5.0);
        a.v.x = 400.0;
        let mut b = Body::new(Point::new(30.0, 0.0), 13.0, 1.0);
        Game::collide(&mut a, &mut b, 32.0);
        assert!(b.down);
        assert!(b.v.x > a.v.x);
        let mut g = Game::new(1280.0, 720.0);
        let p = g.bodies[0].p;
        assert!(g.begin(p));
        g.aim(Point::new(p.x, p.y + 120.0));
        g.release();
        assert!(g.needs_tick());
        g.update(0.05);
        g.hide();
        assert_eq!(g.bodies[0].p, p);
        assert_eq!(g.score, 0);
        assert!(!g.needs_tick());
    }
    #[test]
    fn gutter_and_timeout() {
        let mut g = Game::new(1280.0, 720.0);
        g.rolling = true;
        g.bodies[0].p.x = 0.0;
        g.update(0.01);
        assert!(!g.bodies[0].live);
        for _ in 0..200 {
            g.update(0.05);
        }
        assert!(!g.needs_tick());
        assert_eq!(g.attempt, 1);
    }
}
