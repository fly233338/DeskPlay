use super::table_physics::*;
use crate::shared::{Icon, Point, Primitive};
use std::{collections::VecDeque, sync::Arc, time::Instant};
const FRICTION: f32 = 90.0;
#[derive(Clone)]
struct Snapshot {
    balls: Vec<Ball>,
    thrown: usize,
}
pub struct Game {
    pub balls: Vec<Ball>,
    pub thrown: usize,
    pub score: u32,
    area: Bounds,
    house: Point,
    house_radius: f32,
    radius: f32,
    dimensions: (f32, f32),
    flying: bool,
    aiming: bool,
    sweeping: bool,
    sweep_time: f32,
    pointer: Point,
    samples: VecDeque<(Point, Instant)>,
    snapshot: Option<Snapshot>,
    accumulator: f32,
}
impl Game {
    pub fn new(w: f32, h: f32) -> Self {
        let width = (w - 80.0).min(h * 0.65).max(140.0);
        let area = Bounds {
            left: (w - width) * 0.5,
            right: (w + width) * 0.5,
            top: 55.0,
            bottom: h - 45.0,
        };
        let radius = (width * 0.045).clamp(8.0, 22.0);
        let house_radius = width * 0.28;
        let house = Point::new(w * 0.5, area.top + house_radius + 15.0);
        let mut game = Self {
            balls: vec![],
            thrown: 0,
            score: 0,
            area,
            house,
            house_radius,
            radius,
            dimensions: (w, h),
            flying: false,
            aiming: false,
            sweeping: false,
            sweep_time: 0.0,
            pointer: Point::default(),
            samples: VecDeque::new(),
            snapshot: None,
            accumulator: 0.0,
        };
        game.spawn();
        game
    }
    fn spawn(&mut self) {
        let mut p = Point::new(
            (self.area.left + self.area.right) * 0.5,
            self.area.bottom - self.radius - 10.0,
        );
        if self
            .balls
            .iter()
            .any(|b| b.live && b.p.distance(p) < self.radius * 2.1)
        {
            for n in 1..12 {
                let x = p.x
                    + if n % 2 == 0 { 1.0 } else { -1.0 }
                        * ((n + 1) / 2) as f32
                        * self.radius
                        * 2.1;
                if x > self.area.left + self.radius && x < self.area.right - self.radius {
                    let candidate = Point::new(x, p.y);
                    if self
                        .balls
                        .iter()
                        .all(|b| !b.live || b.p.distance(candidate) > self.radius * 2.1)
                    {
                        p = candidate;
                        break;
                    }
                }
            }
        }
        self.balls.push(Ball::new(p));
    }
    pub fn dimensions(&self) -> (f32, f32) {
        self.dimensions
    }
    pub fn resize(&mut self, w: f32, h: f32) {
        if self.dimensions != (w, h) {
            *self = Self::new(w, h);
        }
    }
    pub fn restart(&mut self) {
        *self = Self::new(self.dimensions.0, self.dimensions.1);
    }
    pub fn moving(&self) -> bool {
        self.flying
    }
    fn sweep_center(&self) -> Option<Point> {
        let b = self.balls.last()?;
        let v = speed(b.v);
        if !self.flying || !b.live || v < 1.0 {
            return None;
        }
        Some(Point::new(
            b.p.x + b.v.x / v * self.radius * 3.0,
            b.p.y + b.v.y / v * self.radius * 3.0,
        ))
    }
    pub fn begin(&mut self, p: Point) -> bool {
        if self.flying {
            if self
                .sweep_center()
                .is_some_and(|c| p.distance(c) <= self.radius * 2.3)
            {
                self.sweeping = true;
                self.pointer = p;
                return true;
            }
            return false;
        }
        if self.thrown >= 4 || p.distance(self.balls.last().unwrap().p) > self.radius {
            return false;
        }
        self.snapshot = Some(Snapshot {
            balls: self.balls.clone(),
            thrown: self.thrown,
        });
        self.aiming = true;
        self.pointer = p;
        self.samples.clear();
        self.samples.push_back((p, Instant::now()));
        true
    }
    pub fn aim(&mut self, p: Point) -> bool {
        self.sample(p, Instant::now())
    }
    fn sample(&mut self, p: Point, now: Instant) -> bool {
        if self.aiming {
            self.pointer = p;
            self.samples.push_back((p, now));
            while self.samples.len() > 2
                && now.duration_since(self.samples[1].1).as_secs_f32() > 0.1
            {
                self.samples.pop_front();
            }
            while self.samples.len() > 32 {
                self.samples.pop_front();
            }
            return true;
        }
        if self.sweeping {
            if self
                .sweep_center()
                .is_some_and(|c| p.distance(c) <= self.radius * 2.3)
            {
                self.sweep_time =
                    (self.sweep_time + p.distance(self.pointer).min(60.0) * 0.002).min(0.14);
            }
            self.pointer = p;
            return true;
        }
        false
    }
    fn velocity(&self) -> Point {
        let Some(&(end, time)) = self.samples.back() else {
            return Point::default();
        };
        let &(start, first) = self.samples.front().unwrap();
        let dt = time.duration_since(first).as_secs_f32();
        if dt < 0.008 || dt > 0.25 {
            return Point::default();
        }
        let mut v = Point::new((end.x - start.x) / dt * 0.65, (end.y - start.y) / dt * 0.65);
        let limit = (2.0 * FRICTION * self.area.height() * 1.08).sqrt();
        let scale = limit / speed(v).max(limit);
        v.x *= scale;
        v.y *= scale;
        v
    }
    pub fn release(&mut self) {
        if self.sweeping {
            self.sweeping = false;
            return;
        }
        if !self.aiming {
            return;
        }
        let v = self.velocity();
        if v.y >= -25.0 {
            self.cancel();
            return;
        }
        self.aiming = false;
        self.balls.last_mut().unwrap().v = v;
        self.thrown += 1;
        self.flying = true;
        self.accumulator = 0.0;
        self.sweep_time = 0.0;
    }
    pub fn cancel(&mut self) -> bool {
        let changed = self.aiming || self.sweeping;
        self.sweeping = false;
        self.sweep_time = 0.0;
        if self.aiming {
            self.aiming = false;
            if let Some(s) = self.snapshot.take() {
                self.balls = s.balls;
                self.thrown = s.thrown;
            }
        }
        changed
    }
    pub fn hide(&mut self) {
        self.cancel();
        if let Some(s) = self.snapshot.take() {
            self.balls = s.balls;
            self.thrown = s.thrown;
        }
        self.flying = false;
        self.accumulator = 0.0;
        self.score = self.total();
    }
    fn total(&self) -> u32 {
        self.balls
            .iter()
            .filter(|b| b.live)
            .map(|b| {
                let d = b.p.distance(self.house) / self.house_radius;
                if d <= 1.0 / 3.0 {
                    3
                } else if d <= 2.0 / 3.0 {
                    2
                } else if d <= 1.0 {
                    1
                } else {
                    0
                }
            })
            .sum()
    }
    pub fn update(&mut self, dt: f32) {
        if !self.flying {
            return;
        }
        if dt > 0.25 {
            self.accumulator = 0.0;
            self.sweep_time = 0.0;
            return;
        }
        self.accumulator += dt.max(0.0);
        while self.accumulator >= STEP {
            self.accumulator -= STEP;
            let last = self.balls.len() - 1;
            for (i, b) in self.balls.iter_mut().enumerate() {
                travel(
                    b,
                    if i == last && self.sweep_time > 0.0 {
                        FRICTION * 0.45
                    } else {
                        FRICTION
                    },
                );
                if b.live
                    && (b.p.x < self.area.left
                        || b.p.x > self.area.right
                        || b.p.y < self.area.top
                        || b.p.y > self.area.bottom)
                {
                    b.live = false;
                    b.v = Point::default();
                }
            }
            collide(&mut self.balls, self.radius, 0.9);
            self.sweep_time = (self.sweep_time - STEP).max(0.0);
            if !moving(&self.balls) {
                self.flying = false;
                self.sweeping = false;
                self.snapshot = None;
                self.score = self.total();
                if self.thrown < 4 {
                    self.spawn();
                }
                break;
            }
        }
    }
    pub fn scenery(&self) -> Vec<Primitive> {
        let mut out = self.area.edges();
        for (scale, color) in [
            (1.0, 0xff668eb7),
            (2.0 / 3.0, 0xffe0e2e5),
            (1.0 / 3.0, 0xffc96d77),
        ] {
            out.push(Primitive::Circle {
                center: self.house,
                radius: self.house_radius * scale,
                color,
                width: 3.0,
            });
        }
        out.push(Primitive::Circle {
            center: self.house,
            radius: 3.0,
            color: 0xffe0e2e5,
            width: 0.0,
        });
        let text = if self.thrown == 4 && !self.flying {
            format!("{} points · R to restart", self.score)
        } else if self.flying {
            format!("{} / 4 · Sweep ahead", self.thrown)
        } else {
            format!("{} / 4 · Swipe up", self.thrown + 1)
        };
        out.push(label(
            Point::new(self.area.left, self.area.top - 32.0),
            text,
        ));
        out
    }
    pub fn objects(&self, icons: &[Arc<Icon>]) -> Vec<Primitive> {
        let mut out = vec![];
        for (i, b) in self.balls.iter().enumerate() {
            if b.live {
                out.push(Primitive::Circle {
                    center: b.p,
                    radius: self.radius,
                    color: 0xff626873,
                    width: 0.0,
                });
                sprite(
                    &mut out,
                    b.p,
                    self.radius * 0.85,
                    if icons.is_empty() {
                        None
                    } else {
                        Some(&icons[i % icons.len()])
                    },
                    0xffe29c55,
                );
            }
        }
        if self.aiming {
            let p = self.balls.last().unwrap().p;
            let v = self.velocity();
            let speed = speed(v);
            if speed > 0.0 {
                out.push(Primitive::Line {
                    from: p,
                    to: Point::new(p.x + v.x / speed * 65.0, p.y + v.y / speed * 65.0),
                    color: 0xffeeeeef,
                    width: 2.0,
                });
            }
        }
        if let Some(p) = self.sweep_center() {
            out.push(Primitive::Circle {
                center: p,
                radius: self.radius * 2.3,
                color: 0x01000000,
                width: 0.0,
            });
            out.push(Primitive::Line {
                from: Point::new(p.x - 12.0, p.y),
                to: Point::new(p.x + 12.0, p.y),
                color: if self.sweep_time > 0.0 {
                    0xffe29c55
                } else {
                    0xff8f949b
                },
                width: 3.0,
            });
        }
        out
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    fn throw(g: &mut Game, velocity: f32) {
        let p = g.balls.last().unwrap().p;
        assert!(g.begin(p));
        let t = g.samples[0].1;
        g.sample(
            Point::new(p.x, p.y - velocity * 0.1 / 0.65),
            t + Duration::from_millis(100),
        );
        g.release();
    }
    #[test]
    fn four_stones_and_score() {
        let mut g = Game::new(1280., 720.);
        for _ in 0..4 {
            throw(&mut g, 220.);
            for _ in 0..1000 {
                g.update(STEP);
                if !g.moving() {
                    break;
                }
            }
            assert!(!g.moving());
        }
        assert_eq!(g.thrown, 4);
        assert_eq!(g.balls.len(), 4);
        for b in &mut g.balls {
            b.live = false;
        }
        g.balls[0] = Ball::new(g.house);
        g.balls[1] = Ball::new(Point::new(g.house.x + g.house_radius * 0.5, g.house.y));
        assert_eq!(g.total(), 5);
    }
    #[test]
    fn sweeping_extends_without_acceleration() {
        let mut a = Game::new(1280., 720.);
        let mut b = Game::new(1280., 720.);
        throw(&mut a, 250.);
        throw(&mut b, 250.);
        let initial = speed(b.balls[0].v);
        for _ in 0..1000 {
            if b.flying {
                b.sweep_time = 0.1;
            }
            a.update(STEP);
            b.update(STEP);
            assert!(speed(b.balls[0].v) <= initial + 0.01);
            if !a.flying && !b.flying {
                break;
            }
        }
        assert!(b.balls[0].p.y < a.balls[0].p.y);
    }
    #[test]
    fn sweep_requires_movement_in_front() {
        let mut g = Game::new(1280.0, 720.0);
        throw(&mut g, 250.0);
        let p = g.sweep_center().unwrap();
        assert!(g.begin(p));
        g.aim(p);
        assert_eq!(g.sweep_time, 0.0);
        g.aim(Point::new(p.x + 12.0, p.y));
        assert!(g.sweep_time > 0.0);
        g.release();
        for _ in 0..30 {
            g.update(STEP);
        }
        assert_eq!(g.sweep_time, 0.0);
        assert!(!g.begin(Point::new(0.0, 0.0)));
    }
    #[test]
    fn cancel_and_downward_rejection() {
        let mut g = Game::new(1280., 720.);
        throw(&mut g, -200.);
        assert_eq!(g.thrown, 0);
        assert!(!g.moving());
        let p = g.balls[0].p;
        throw(&mut g, 250.);
        g.update(0.1);
        g.hide();
        assert_eq!(g.thrown, 0);
        assert_eq!(g.balls[0].p, p);
        assert!(!g.moving());
    }
}
