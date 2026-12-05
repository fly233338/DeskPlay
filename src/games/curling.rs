use super::table_physics::*;
use crate::shared::language::{Language, Text};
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
    pub low_sensitivity: bool,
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
        let area = Bounds {
            left: 0.0,
            top: 0.0,
            right: w,
            bottom: h,
        };
        let radius = (h * 0.03).clamp(8.0, 22.0);
        let house_radius = (h * 0.18).min(w * 0.16);
        let house = Point::new(w - house_radius - 36.0, h * 0.5);
        let mut game = Self {
            balls: vec![],
            thrown: 0,
            score: 0,
            low_sensitivity: true,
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
            self.area.left + self.radius + 36.0,
            (self.area.top + self.area.bottom) * 0.5,
        );
        if self
            .balls
            .iter()
            .any(|b| b.live && b.p.distance(p) < self.radius * 2.1)
        {
            for n in 1..12 {
                let y = p.y
                    + if n % 2 == 0 { 1.0 } else { -1.0 }
                        * ((n + 1) / 2) as f32
                        * self.radius
                        * 2.1;
                if y > self.area.top + self.radius && y < self.area.bottom - self.radius {
                    let candidate = Point::new(p.x, y);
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
            if self.sweep_center().is_some_and(|c| {
                p.distance(c) <= self.radius * 2.3 && self.pointer.distance(c) <= self.radius * 2.3
            }) {
                let distance = p.distance(self.pointer).min(self.radius * 2.0);
                let limit = self.speed_limit() * 1.35;
                let ball = self.balls.last_mut().unwrap();
                let current = speed(ball.v);
                if distance > 0.0 && current > 1.0 {
                    // Arcade sweeping adds speed along actual travel, including after rebounds.
                    // Distance-driven energy means holding still never accelerates the stone.
                    let next = (current + distance * 0.8).min(limit).max(current);
                    ball.v.x *= next / current;
                    ball.v.y *= next / current;
                    self.sweep_time = 0.14;
                }
            }
            self.pointer = p;
            return true;
        }
        false
    }
    fn speed_limit(&self) -> f32 {
        (2.0 * FRICTION * self.area.width() * 1.08).sqrt()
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
        let gain = if self.low_sensitivity { 0.30 } else { 0.50 };
        let mut v = Point::new((end.x - start.x) / dt * gain, (end.y - start.y) / dt * gain);
        let limit = self.speed_limit() * 0.85;
        let scale = limit / speed(v).max(limit);
        v.x *= scale;
        v.y *= scale;
        v
    }
    pub fn release(&mut self) {
        if self.sweeping {
            self.sweeping = false;
            self.sweep_time = 0.0;
            return;
        }
        if !self.aiming {
            return;
        }
        let v = self.velocity();
        if v.x <= 25.0 {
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
            for b in &mut self.balls {
                travel(b, FRICTION, STEP);
                cushion(b, self.area, self.radius);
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
    pub fn scenery(&self, language: Language) -> Vec<Primitive> {
        let mut out = vec![label(
            Point::new(64.0, 16.0),
            language.text(Text::CurlingControls).into(),
        )];
        for (scale, color) in [
            (1.0, 0x88364c62),
            (2.0 / 3.0, 0x8877797a),
            (1.0 / 3.0, 0x886b3a40),
        ] {
            out.push(Primitive::Circle {
                center: self.house,
                radius: self.house_radius * scale,
                color,
                width: 1.0,
            });
        }
        let text = if self.thrown == 4 && !self.flying {
            language.format(Text::CurlingFinished, &[&self.score])
        } else if self.flying {
            language.format(Text::CurlingProgress, &[&self.thrown])
        } else {
            language.format(Text::CurlingProgress, &[&(self.thrown + 1)])
        };
        out.push(label(
            Point::new(
                self.house.x - self.house_radius,
                self.house.y + self.house_radius + 16.0,
            ),
            text,
        ));
        out
    }
    pub fn objects(&self, icons: &[Arc<Icon>], _language: Language) -> Vec<Primitive> {
        let mut out = vec![];
        if let Some(image) = icons.first() {
            out.push(Primitive::Image {
                at: Point::new(self.house.x - self.radius, self.house.y - self.radius),
                size: Point::new(self.radius * 2.0, self.radius * 2.0),
                image: image.clone(),
            });
        } else {
            out.push(Primitive::Circle {
                center: self.house,
                radius: self.radius,
                color: 0xffaab3bd,
                width: 0.0,
            });
        }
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
                    0xffe29c55,
                );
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
                width: 1.0,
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
            Point::new(p.x + velocity * 0.1 / 0.30, p.y),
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
        g.restart();
        assert_eq!(g.thrown, 0);
        assert_eq!(g.score, 0);
        assert_eq!(g.balls.len(), 1);
        throw(&mut g, 220.0);
        assert!(g.moving());
        assert_eq!(g.thrown, 1);
        // Restore four entries for the following independent ring-scoring assertions.
        while g.balls.len() < 4 {
            g.balls.push(Ball::new(Point::default()));
        }
        for b in &mut g.balls {
            b.live = false;
        }
        g.balls[0] = Ball::new(g.house);
        g.balls[1] = Ball::new(Point::new(g.house.x + g.house_radius * 0.5, g.house.y));
        assert_eq!(g.total(), 5);
    }
    #[test]
    fn rubbing_accelerates_only_with_motion_and_preserves_direction() {
        let mut g = Game::new(1280.0, 720.0);
        throw(&mut g, 200.0);
        let cue = g.sweep_center().unwrap();
        assert!(g.begin(cue));
        let initial = speed(g.balls[0].v);
        g.aim(cue);
        assert_eq!(speed(g.balls[0].v), initial);
        g.aim(Point::new(0.0, 0.0));
        g.aim(cue);
        assert_eq!(speed(g.balls[0].v), initial);
        for i in 0..80 {
            g.aim(Point::new(
                cue.x,
                cue.y + if i % 2 == 0 { 12.0 } else { -12.0 },
            ));
        }
        let boosted = speed(g.balls[0].v);
        assert!(boosted > initial * 1.5);
        assert!(boosted <= g.speed_limit() * 1.35 + 0.01);
        assert_eq!(g.balls[0].v.y, 0.0);
        g.update(STEP);
        assert!(speed(g.balls[0].v) < boosted);
        g.release();
        let released = speed(g.balls[0].v);
        g.aim(cue);
        assert_eq!(speed(g.balls[0].v), released);
        assert_eq!(g.sweep_time, 0.0);
        g.balls[0].v = Point::new(-100.0, 50.0);
        let cue = g.sweep_center().unwrap();
        assert!(g.begin(cue));
        g.aim(Point::new(cue.x + 8.0, cue.y));
        assert!(g.balls[0].v.x < -100.0);
        assert!((g.balls[0].v.y / g.balls[0].v.x + 0.5).abs() < 0.001);
        g.cancel();
        let velocity = g.balls[0].v;
        g.aim(cue);
        assert_eq!(g.balls[0].v, velocity);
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
    fn cancel_and_leftward_rejection() {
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
    #[test]
    fn horizontal_sensitivity_and_four_wall_bounces() {
        let mut g = Game::new(1280.0, 720.0);
        assert!(g.balls[0].p.x < g.house.x);
        let p = g.balls[0].p;
        g.begin(p);
        let t = g.samples[0].1;
        g.sample(Point::new(p.x + 50.0, p.y), t + Duration::from_millis(100));
        let low = g.velocity();
        g.low_sensitivity = false;
        let normal = g.velocity();
        assert!((low.x - 150.0).abs() < 0.01);
        assert!((normal.x - 250.0).abs() < 0.01);
        assert!(
            !g.objects(&[], Language::English)
                .iter()
                .any(|p| matches!(p, Primitive::Line { .. }))
        );
        g.cancel();
        let r = g.radius;
        for (p, v) in [
            (Point::new(r + 0.1, 360.0), Point::new(-100.0, 10.0)),
            (Point::new(1280.0 - r - 0.1, 360.0), Point::new(100.0, 10.0)),
            (Point::new(640.0, r + 0.1), Point::new(10.0, -100.0)),
            (Point::new(640.0, 720.0 - r - 0.1), Point::new(10.0, 100.0)),
        ] {
            g.balls = vec![Ball::new(p)];
            g.balls[0].v = v;
            g.flying = true;
            g.accumulator = 0.0;
            g.update(STEP);
            assert!(g.balls[0].live);
            if v.x.abs() == 100.0 {
                assert!(g.balls[0].v.x * v.x < 0.0);
            } else {
                assert!(g.balls[0].v.y * v.y < 0.0);
            }
        }
    }
}
