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
        if !ball.live || dt <= 0.0 {
            return;
        }
        let slip = Point::new(ball.v.x - self.surface.x, ball.v.y - self.surface.y);
        let relative = speed(slip);
        let mut remaining = dt;
        if relative > 0.01 {
            // u = v - r*omega; du/dt = -(1 + 5/2)*a for a solid sphere.
            let slide = remaining.min(relative / (3.5 * 250.0));
            let acceleration = Point::new(250.0 * slip.x / relative, 250.0 * slip.y / relative);
            ball.p.x += ball.v.x * slide - 0.5 * acceleration.x * slide * slide;
            ball.p.y += ball.v.y * slide - 0.5 * acceleration.y * slide * slide;
            ball.v.x -= acceleration.x * slide;
            ball.v.y -= acceleration.y * slide;
            self.surface.x += 2.5 * acceleration.x * slide;
            self.surface.y += 2.5 * acceleration.y * slide;
            remaining -= slide;
        }
        if remaining > 0.0 {
            // Consume the rest of the step as rolling, stopping at the exact stop time.
            // Moving first and applying drag afterwards overran both transitions.
            let v = speed(ball.v);
            let rolling = remaining.min(v / super::FRICTION);
            if v > 0.0 {
                let distance = v * rolling - 0.5 * super::FRICTION * rolling * rolling;
                ball.p.x += ball.v.x / v * distance;
                ball.p.y += ball.v.y / v * distance;
                let factor = (v - super::FRICTION * rolling).max(0.0) / v;
                ball.v.x *= factor;
                ball.v.y *= factor;
            }
            self.surface = ball.v;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn centre_hit_transition_is_step_independent_and_stun_is_nearly_tangent() {
        use super::super::super::table_physics::collide;
        let mut coarse = Ball::new(Point::default());
        coarse.v = Point::new(600.0, 0.0);
        let mut fine = coarse.clone();
        let mut a = Spin::launch(coarse.v, 0.0);
        let mut b = a;
        a.travel(&mut coarse, 0.9);
        for _ in 0..216 {
            b.travel(&mut fine, 1.0 / 240.0);
        }
        assert!(coarse.p.distance(fine.p) < 0.02 && coarse.v.distance(fine.v) < 0.02);
        assert_eq!(fine.p.y, 0.0);
        assert!(b.surface.x > 0.0); // Centre-tip launch naturally develops forward roll.
        for restitution in [1.0, 0.96] {
            let mut cue = Ball::new(Point::default());
            cue.v = Point::new(600.0, 0.0);
            let mut pair = [cue, Ball::new(Point::new(14.0, 14.0))];
            assert_eq!(collide(&mut pair, 10.0, restitution).len(), 1);
            let cosine = (pair[0].v.x * pair[1].v.x + pair[0].v.y * pair[1].v.y)
                / (speed(pair[0].v) * speed(pair[1].v));
            assert!(cosine.abs() < 0.021); // Exactly 90 degrees for elastic no-spin impact.
        }
    }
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
