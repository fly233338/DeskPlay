use super::super::table_physics::{Ball, speed};
use crate::shared::Point;

/// Surface rolling velocity r*omega in the table plane (no sidespin).
/// Solid-sphere inertia gives a 5/2 angular response to cloth friction.
/// See https://ekiefl.github.io/2020/04/24/pooltool-theory/ (sliding/rolling).
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Spin {
    surface: Point,
}
impl Spin {
    pub fn launch(velocity: Point, height: f32) -> Self {
        // Tip travel is restricted to +/- half a ball radius to avoid miscue territory.
        Self {
            surface: Point::new(velocity.x * 1.25 * height, velocity.y * 1.25 * height),
        }
    }
    pub fn moving(self) -> bool {
        speed(self.surface) > 0.01
    }
    pub fn distance_bound(self, velocity: Point) -> f32 {
        (speed(velocity).powi(2) + 0.4 * speed(self.surface).powi(2)) / (2.0 * super::FRICTION)
    }
    pub fn cushion(&mut self, velocity: Point) {
        self.surface = velocity;
    }
    pub fn travel(&mut self, ball: &mut Ball, dt: f32) {
        if !ball.live {
            return;
        }
        ball.p.x += ball.v.x * dt;
        ball.p.y += ball.v.y * dt;
        let slip = Point::new(ball.v.x - self.surface.x, ball.v.y - self.surface.y);
        let relative = speed(slip);
        if relative > 0.01 {
            let amount = (250.0 * dt).min(relative / 3.5);
            let dx = slip.x / relative * amount;
            let dy = slip.y / relative * amount;
            ball.v.x -= dx;
            ball.v.y -= dy;
            self.surface.x += 2.5 * dx;
            self.surface.y += 2.5 * dy;
        } else {
            let v = speed(ball.v);
            let next = (v - super::FRICTION * dt).max(0.0);
            if v > 0.0 {
                ball.v.x *= next / v;
                ball.v.y *= next / v;
            }
            self.surface = ball.v;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn retained_spin_follows_or_draws_after_contact_without_adding_energy() {
        for height in [-1.0, 1.0] {
            let mut spin = Spin::launch(Point::new(600.0, 0.0), height);
            let mut ball = Ball::new(Point::default());
            let before = 0.4 * speed(spin.surface).powi(2);
            for _ in 0..30 {
                spin.travel(&mut ball, 1.0 / 120.0);
            }
            assert!(ball.v.x * height > 0.0);
            assert!(speed(ball.v).powi(2) + 0.4 * speed(spin.surface).powi(2) <= before + 0.1);
            for _ in 0..3000 {
                spin.travel(&mut ball, 1.0 / 120.0);
            }
            assert_eq!(speed(ball.v), 0.0);
            assert!(!spin.moving());
        }
    }
}
