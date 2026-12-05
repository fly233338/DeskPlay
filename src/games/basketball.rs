mod physics;
use crate::shared::{Dot, Point, Primitive};
pub use physics::RADIUS;
use physics::{Body, GRAVITY, Hoop, MAX_SPEED, STEP, advance};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Ready,
    Aiming,
    Flying,
}

pub struct Game {
    pub phase: Phase,
    pub position: Point,
    pub score: u32,
    pub shot_id: u64,
    pub hoop: Hoop,
    origin: Point,
    aim: Point,
    drag_start: Point,
    velocity: Point,
    width: f32,
    height: f32,
    accumulator: f32,
    flight_time: f32,
    settled_time: f32,
    scored_at: Option<f32>,
    random: u64,
}

impl Game {
    pub fn new(width: f32, height: f32) -> Self {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u64;
        Self::with_seed(width, height, seed)
    }
    fn with_seed(width: f32, height: f32, seed: u64) -> Self {
        let mut game = Self {
            phase: Phase::Ready,
            position: Point::default(),
            score: 0,
            shot_id: 0,
            hoop: Hoop::new(width, height),
            origin: Point::default(),
            aim: Point::default(),
            drag_start: Point::default(),
            velocity: Point::default(),
            width,
            height,
            accumulator: 0.0,
            flight_time: 0.0,
            settled_time: 0.0,
            scored_at: None,
            random: seed,
        };
        game.next_ball();
        game
    }
    fn random_unit(&mut self) -> f32 {
        // SplitMix64: inexpensive non-cryptographic randomness, reproducible with a test seed.
        self.random = self.random.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.random;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        ((z ^ (z >> 31)) >> 40) as f32 / 16_777_216.0
    }
    fn next_ball(&mut self) {
        let minimum_gap = 420.0_f32.min((self.width - 340.0).max(120.0));
        let max_origin_x = self.width - RADIUS - 180.0 - 16.0;
        let left = 128.0_f32.min(self.width * 0.3);
        let right = (self.width * 0.48)
            .min(max_origin_x - minimum_gap)
            .max(left);
        let top = 208.0_f32.min(self.height * 0.5);
        let bottom = (self.height - 110.0).max(top);
        self.hoop.center = Point::new(
            left + (right - left) * self.random_unit(),
            top + (bottom - top) * self.random_unit(),
        );
        let reach = 0.90 * MAX_SPEED * MAX_SPEED / GRAVITY;
        let far = (max_origin_x - self.hoop.center.x).min(reach);
        let near = minimum_gap.min(far);
        let gap = near + (far - near) * self.random_unit();
        // The projectile envelope bounds upward shots as well as horizontal range.
        let rise_limit = (reach * reach - gap * gap) / (2.0 * reach);
        let vertical = (self.height * 0.35).min(280.0);
        let high = (self.hoop.center.y - vertical).max(RADIUS + 32.0);
        let low = (self.hoop.center.y + vertical.min(rise_limit * 0.9))
            .min(self.height - RADIUS - 32.0)
            .max(high);
        self.origin = Point::new(
            self.hoop.center.x + gap,
            high + (low - high) * self.random_unit(),
        );
        self.shot_id = self.shot_id.wrapping_add(1);
        self.reset();
    }
    /// Cancel an unfinished shot without changing the current position or earned points.
    pub fn reset(&mut self) {
        self.phase = Phase::Ready;
        self.position = self.origin;
        self.aim = self.origin;
        self.drag_start = self.origin;
        self.velocity = Point::default();
        self.accumulator = 0.0;
        self.flight_time = 0.0;
        self.settled_time = 0.0;
        self.scored_at = None;
    }
    pub fn resize(&mut self, width: f32, height: f32) {
        if (self.width, self.height) != (width, height) {
            self.width = width;
            self.height = height;
            self.hoop = Hoop::new(width, height);
            self.next_ball();
        } else {
            self.reset();
        }
    }
    pub fn dimensions(&self) -> (f32, f32) {
        (self.width, self.height)
    }
    pub fn restart(&mut self) {
        self.score = 0;
        self.next_ball();
    }
    pub fn feedback(&self) -> bool {
        self.scored_at.is_some()
    }
    pub fn movable_icons(&self) -> Vec<crate::shared::placement::MovableIcon> {
        if self.phase != Phase::Ready {
            return vec![];
        }
        vec![crate::shared::placement::MovableIcon {
            id: 0,
            center: self.position,
            radius: RADIUS,
        }]
    }
    pub fn place_icon(&mut self, id: usize, point: Point) -> bool {
        if id != 0 || self.phase != Phase::Ready {
            return false;
        }
        let p = Point::new(
            point.x.clamp(RADIUS, self.width - RADIUS),
            point.y.clamp(RADIUS, self.height - RADIUS),
        );
        let (a, b) = self.hoop.board();
        let closest = Point::new(p.x.clamp(a.x, b.x), p.y.clamp(a.y, b.y));
        if p.distance(closest) < RADIUS
            || [self.hoop.left(), self.hoop.right()]
                .iter()
                .any(|&rim| p.distance(rim) < RADIUS + physics::RIM_RADIUS)
        {
            return false;
        }
        self.restore_icon(0, p);
        true
    }
    pub fn restore_icon(&mut self, id: usize, p: Point) {
        if id == 0 && self.phase == Phase::Ready {
            self.origin = p;
            self.position = p;
            self.aim = p;
            self.drag_start = p;
        }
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
    pub fn cancel_aim(&mut self) -> bool {
        if self.phase != Phase::Aiming {
            return false;
        }
        self.reset();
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
        let scale = 5.0 * (180.0 / dx.hypot(dy).max(180.0));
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
            // A native popup menu or suspend can stall dispatch. Preserve the shot and
            // discard the gap instead of jumping physics forward or cancelling the game.
            self.accumulator = 0.0;
            return;
        }
        self.accumulator += elapsed.max(0.0);
        while self.accumulator >= STEP {
            let mut body = Body {
                position: self.position,
                velocity: self.velocity,
            };
            let contact = advance(&mut body, self.hoop, self.width, self.height, STEP);
            self.position = body.position;
            self.velocity = body.velocity;
            self.flight_time += STEP;
            self.accumulator -= STEP;
            if contact.scored && self.scored_at.is_none() {
                self.score += 2;
                self.scored_at = Some(self.flight_time);
            }
            if self.position.y >= self.height - RADIUS - 1.0
                && self.velocity.x.hypot(self.velocity.y) < 35.0
            {
                self.settled_time += STEP;
            } else {
                self.settled_time = 0.0;
            }
            if self.flight_time >= 6.0
                || self.settled_time >= 0.35
                || self
                    .scored_at
                    .is_some_and(|at| self.flight_time - at >= 1.0)
            {
                self.next_ball();
                break;
            }
        }
    }
    pub fn trajectory(&self, dots: &mut Vec<Dot>) {
        dots.clear();
        if self.phase != Phase::Aiming || self.aim.distance(self.drag_start) < 6.0 {
            return;
        }
        let mut body = Body {
            position: self.origin,
            velocity: self.launch_velocity(),
        };
        for i in 0..720 {
            if advance(&mut body, self.hoop, self.width, self.height, STEP).collided {
                break;
            }
            if body.velocity.y >= 0.0 && body.position.y >= self.hoop.center.y - 32.0 {
                break;
            }
            if i % 6 == 5 && body.position.y >= 0.0 {
                dots.push(Dot {
                    center: body.position,
                    radius: 2.5,
                    color: 0xfff4ead5,
                });
            }
        }
    }
    pub fn scenery(&self) -> Vec<Primitive> {
        let mut scene = vec![Primitive::Text {
            at: Point::new(self.hoop.center.x - 16.0, self.hoop.center.y - 136.0),
            text: self.score.to_string(),
            size: 24.0,
        }];
        if self.feedback() {
            scene.push(Primitive::Text {
                at: Point::new(self.hoop.right().x + 12.0, self.hoop.center.y - 36.0),
                text: "+2".into(),
                size: 20.0,
            });
        }
        scene
    }
    pub fn icon_scenery(&self, icons: &[std::sync::Arc<crate::shared::Icon>]) -> Vec<Primitive> {
        let mut scene = self.scenery();
        let (min, max) = self.hoop.board();
        let size = max.x - min.x;
        for row in 0..5 {
            let at = Point::new(min.x, min.y + row as f32 * size);
            if let Some(image) = icons.get(2 % icons.len().max(1)) {
                scene.push(Primitive::Image {
                    at,
                    size: Point::new(size, size),
                    image: image.clone(),
                });
            } else {
                scene.push(Primitive::Line {
                    from: Point::new(at.x + size / 2.0, at.y + size / 2.0),
                    to: Point::new(at.x + size / 2.0, at.y + size / 2.0 + 0.01),
                    color: 0xffaab3bd,
                    width: size,
                });
            }
        }
        for (i, center) in [self.hoop.left(), self.hoop.right()]
            .into_iter()
            .enumerate()
        {
            let r = physics::RIM_RADIUS;
            if let Some(image) = icons.get(i % icons.len().max(1)) {
                scene.push(Primitive::Image {
                    at: Point::new(center.x - r, center.y - r),
                    size: Point::new(r * 2.0, r * 2.0),
                    image: image.clone(),
                });
            } else {
                scene.push(Primitive::Circle {
                    center,
                    radius: r,
                    color: 0xffaab3bd,
                    width: 0.0,
                });
            }
        }
        scene
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn icon_hoop_matches_colliders_and_preserves_opening() {
        let g = Game::with_seed(1280.0, 720.0, 1);
        let icons = vec![std::sync::Arc::new(crate::shared::Icon {
            width: 1,
            height: 1,
            pixels: vec![0xffffffff],
        })];
        let scene = g.icon_scenery(&icons);
        let centers: Vec<_> = scene
            .iter()
            .filter_map(|item| {
                if let Primitive::Image { at, size, .. } = item
                    && (size.x - physics::RIM_RADIUS * 2.0).abs() < 0.001
                {
                    assert_eq!(
                        *size,
                        Point::new(physics::RIM_RADIUS * 2.0, physics::RIM_RADIUS * 2.0)
                    );
                    Some(Point::new(at.x + size.x / 2.0, at.y + size.y / 2.0))
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(centers.len(), 7);
        assert_eq!(&centers[5..], &[g.hoop.left(), g.hoop.right()]);
        let (min, max) = g.hoop.board();
        assert_eq!(max.x - min.x, physics::RIM_RADIUS * 2.0);
        assert_eq!(max.y - min.y, physics::RIM_RADIUS * 10.0);
        assert!(max.y < g.hoop.center.y - physics::RIM_RADIUS);
        assert!(
            (g.hoop.right().x - g.hoop.left().x - 2.0 * physics::RIM_RADIUS - 88.0).abs() < 0.001
        );
        assert_eq!(
            g.icon_scenery(&[])
                .iter()
                .filter(|p| matches!(p, Primitive::Circle { .. }))
                .count(),
            2
        );
    }
    #[test]
    fn click_cancel_and_repeated_launch() {
        let mut g = Game::with_seed(1200.0, 900.0, 1);
        let origin = g.origin;
        assert!(g.begin(Point::new(origin.x + 12.0, origin.y)));
        g.release();
        assert_eq!(g.phase, Phase::Ready);
        assert_eq!(g.position, origin);
        g.begin(origin);
        g.aim(Point::new(origin.x + 100.0, origin.y + 100.0));
        g.release();
        assert!(!g.begin(origin));
        g.reset();
        assert_eq!(g.position, origin);
    }
    #[test]
    fn preview_uses_actual_motion_until_first_contact() {
        let mut g = Game::with_seed(1200.0, 900.0, 4);
        g.begin(g.origin);
        g.aim(Point::new(g.origin.x + 400.0, g.origin.y + 300.0));
        let v = g.launch_velocity();
        assert!((v.x.hypot(v.y) - MAX_SPEED).abs() < 0.01);
        let mut dots = Vec::new();
        g.trajectory(&mut dots);
        assert!(!dots.is_empty());
        g.release();
        let mut sample = 0;
        for step in 0..720 {
            if sample == dots.len() {
                break;
            }
            g.update(STEP);
            if step % 6 == 5 && g.position.y >= 0.0 {
                assert!(g.position.distance(dots[sample].center) < 0.02);
                sample += 1;
            }
        }
        assert_eq!(sample, dots.len());
    }
    #[test]
    fn high_arc_reenters_view_but_preview_stops_above_rim() {
        let mut g = Game::with_seed(1280., 720., 1);
        g.origin = Point::new(900., 150.);
        g.position = g.origin;
        g.begin(g.origin);
        g.aim(Point::new(960., 300.));
        let mut dots = Vec::new();
        g.trajectory(&mut dots);
        assert!(
            dots.windows(2)
                .any(|pair| pair[0].center.distance(pair[1].center) > 100.)
        );
        assert!(dots.iter().all(|dot| dot.center.y >= 0.));
        assert!(dots.last().unwrap().center.y <= g.hoop.center.y - 32.);
        g.release();
        let mut above = false;
        let mut returned = false;
        for _ in 0..300 {
            g.update(STEP);
            above |= g.position.y < 0.;
            returned |= above && g.position.y >= 0.;
        }
        assert!(above && returned);
    }

    #[test]
    fn one_score_per_ball_and_next_ball_after_feedback() {
        let mut g = Game::with_seed(1200.0, 900.0, 1);
        let shot = g.shot_id;
        g.phase = Phase::Flying;
        g.position = Point::new(g.hoop.center.x, g.hoop.center.y - 2.0);
        g.velocity = Point::new(0.0, 300.0);
        g.update(STEP);
        assert_eq!(g.score, 2);
        g.position.y = g.hoop.center.y - 2.0;
        g.velocity.y = 300.0;
        g.update(STEP);
        assert_eq!(g.score, 2);
        for _ in 0..130 {
            g.update(STEP);
        }
        assert_eq!(g.phase, Phase::Ready);
        assert_eq!(g.shot_id, shot + 1);
        assert_eq!(g.score, 2);
        g.reset();
        g.resize(1000.0, 800.0);
        assert_eq!(g.score, 2);
        g.restart();
        assert_eq!(g.score, 0);
    }
    #[test]
    fn random_origins_are_clear_asymmetric_and_reachable() {
        for (width, height) in [(800.0, 500.0), (1280.0, 720.0), (2560.0, 1440.0)] {
            let mut g = Game::with_seed(width, height, 33);
            let first = g.origin;
            for _ in 0..200 {
                assert!(g.origin.x > g.hoop.right().x + RADIUS);
                assert!(g.origin.x <= width - RADIUS - 31.0);
                assert!(g.origin.y >= RADIUS && g.origin.y <= height - RADIUS);
                assert!(g.origin.x - g.hoop.center.x >= 419.99);
                assert!(g.hoop.board().0.y >= 0.0 && g.hoop.board().0.x >= 0.0);
                let x = g.origin.x - g.hoop.center.x;
                let rise = g.origin.y - g.hoop.center.y;
                let minimum_speed_squared = GRAVITY * (rise + x.hypot(rise));
                assert!(minimum_speed_squared < MAX_SPEED * MAX_SPEED);
                g.next_ball();
            }
            assert_ne!(g.origin, first);
        }
    }
    #[test]
    fn missed_shot_resets_but_stalled_animation_preserves_flight() {
        let mut g = Game::with_seed(1200.0, 900.0, 7);
        let shot = g.shot_id;
        g.begin(g.origin);
        g.aim(Point::new(g.origin.x - 100.0, g.origin.y));
        g.release();
        for _ in 0..800 {
            g.update(STEP);
        }
        assert_eq!(g.phase, Phase::Ready);
        assert!(g.shot_id > shot);
        g.begin(g.origin);
        g.aim(Point::new(g.origin.x + 100.0, g.origin.y));
        g.release();
        let before = g.position;
        g.update(1.0);
        assert_eq!(g.phase, Phase::Flying);
        assert_eq!(g.position, before);
        assert!(!g.cancel_aim());
        g.update(STEP);
        assert_ne!(g.position, before);
    }
}
