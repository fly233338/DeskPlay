use crate::shared::{Dot, Point};

const STEP: f32 = 1.0 / 120.0;
const GRAVITY: f32 = 800.0;
pub const RADIUS: f32 = 24.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Ready,
    Aiming,
    Flying,
}

pub struct Game {
    pub phase: Phase,
    pub position: Point,
    origin: Point,
    aim: Point,
    drag_start: Point,
    velocity: Point,
    width: f32,
    height: f32,
    accumulator: f32,
    flight_time: f32,
}

impl Game {
    pub fn new(width: f32, height: f32) -> Self {
        let origin = Point::new(width * 0.75, height * 0.7);
        Self {
            phase: Phase::Ready,
            position: origin,
            origin,
            aim: origin,
            drag_start: origin,
            velocity: Point::default(),
            width,
            height,
            accumulator: 0.0,
            flight_time: 0.0,
        }
    }

    pub fn reset(&mut self) {
        self.phase = Phase::Ready;
        self.position = self.origin;
        self.aim = self.origin;
        self.drag_start = self.origin;
        self.velocity = Point::default();
        self.accumulator = 0.0;
        self.flight_time = 0.0;
    }

    pub fn begin(&mut self, point: Point) -> bool {
        if self.phase != Phase::Ready || point.distance(self.origin) > RADIUS {
            return false;
        }
        self.phase = Phase::Aiming;
        self.drag_start = point;
        self.aim = point;
        true
    }

    pub fn aim(&mut self, point: Point) {
        if self.phase == Phase::Aiming {
            self.aim = point;
        }
    }

    fn launch_velocity(&self) -> Point {
        let dx = self.drag_start.x - self.aim.x;
        let dy = self.drag_start.y - self.aim.y;
        let length = dx.hypot(dy);
        let scale = 5.0 * (180.0 / length.max(180.0));
        Point::new(dx * scale, dy * scale)
    }

    pub fn release(&mut self) {
        if self.phase != Phase::Aiming {
            return;
        }
        if self.aim.distance(self.drag_start) < 6.0 {
            self.reset();
            return;
        }
        self.velocity = self.launch_velocity();
        self.phase = Phase::Flying;
    }

    pub fn update(&mut self, elapsed: f32) {
        if self.phase != Phase::Flying {
            return;
        }
        if elapsed > 0.25 {
            self.reset();
            return;
        }
        self.accumulator += elapsed.max(0.0);
        while self.accumulator >= STEP {
            self.position.x += self.velocity.x * STEP;
            self.position.y += self.velocity.y * STEP + 0.5 * GRAVITY * STEP * STEP;
            self.velocity.y += GRAVITY * STEP;
            self.accumulator -= STEP;
            self.flight_time += STEP;
            if self.position.x < RADIUS
                || self.position.x > self.width - RADIUS
                || self.position.y < RADIUS
                || self.position.y > self.height - RADIUS
                || self.flight_time > 6.0
            {
                self.reset();
                break;
            }
        }
    }

    pub fn trajectory(&self, dots: &mut Vec<Dot>) {
        dots.clear();
        if self.phase != Phase::Aiming || self.aim.distance(self.drag_start) < 6.0 {
            return;
        }
        let v = self.launch_velocity();
        for i in 1..=32 {
            let t = i as f32 * 0.045;
            let center = Point::new(
                self.origin.x + v.x * t,
                self.origin.y + v.y * t + 0.5 * GRAVITY * t * t,
            );
            if center.x < RADIUS
                || center.x > self.width - RADIUS
                || center.y < RADIUS
                || center.y > self.height - RADIUS
            {
                break;
            }
            dots.push(Dot {
                center,
                radius: 2.5,
                color: 0xff_f4_ea_d5,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn click_cancel_and_repeated_launch() {
        let mut g = Game::new(1000.0, 800.0);
        assert!(g.begin(Point::new(g.origin.x + 12.0, g.origin.y)));
        g.release();
        assert_eq!(g.phase, Phase::Ready);
        assert!(g.begin(g.origin));
        g.aim(Point::new(850.0, 660.0));
        g.release();
        assert!(!g.begin(g.origin));
        assert_eq!(g.phase, Phase::Flying);
        g.reset();
        assert_eq!(g.position, g.origin);
        assert_eq!(g.phase, Phase::Ready);
    }

    #[test]
    fn preview_matches_fixed_step_flight_and_caps_force() {
        let mut g = Game::new(2000.0, 1600.0);
        g.begin(g.origin);
        g.aim(Point::new(g.origin.x + 400.0, g.origin.y + 300.0));
        let v = g.launch_velocity();
        assert!((v.x.hypot(v.y) - 900.0).abs() < 0.01);
        let start = g.origin;
        g.release();
        for _ in 0..60 {
            g.update(STEP);
        }
        assert!((g.position.x - (start.x + v.x * 0.5)).abs() < 0.02);
        assert!((g.position.y - (start.y + v.y * 0.5 + 0.5 * GRAVITY * 0.25)).abs() < 0.02);
        g.update(1.0);
        assert_eq!(g.phase, Phase::Ready);
    }

    #[test]
    fn missed_shot_eventually_resets() {
        let mut g = Game::new(1000.0, 800.0);
        g.begin(g.origin);
        g.aim(Point::new(g.origin.x, g.origin.y + 100.0));
        g.release();
        for _ in 0..1000 {
            g.update(STEP);
        }
        assert_eq!(g.phase, Phase::Ready);
    }
}
