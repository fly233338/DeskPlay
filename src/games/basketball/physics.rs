use crate::shared::Point;

pub const RADIUS: f32 = 24.0;
pub const GRAVITY: f32 = 800.0;
pub const MAX_SPEED: f32 = 900.0;
pub const STEP: f32 = 1.0 / 120.0;
pub(super) const RIM_RADIUS: f32 = 16.0;

#[derive(Clone, Copy, Debug)]
pub struct Hoop {
    pub center: Point,
    pub half_width: f32,
}
impl Hoop {
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            center: Point::new((width * 0.18).max(84.0).min(width * 0.4), height * 0.42),
            half_width: 44.0 + RIM_RADIUS,
        }
    }
    pub fn left(self) -> Point {
        Point::new(self.center.x - self.half_width, self.center.y)
    }
    pub fn right(self) -> Point {
        Point::new(self.center.x + self.half_width, self.center.y)
    }
    pub fn board(self) -> (Point, Point) {
        let size = RIM_RADIUS * 2.0;
        let bottom = self.center.y - RIM_RADIUS - 12.0;
        (
            Point::new(self.left().x - RIM_RADIUS - 4.0 - size, bottom - 5.0 * size),
            Point::new(self.left().x - RIM_RADIUS - 4.0, bottom),
        )
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub position: Point,
    pub velocity: Point,
}
#[derive(Default)]
pub struct Contact {
    pub collided: bool,
    pub scored: bool,
}

fn reflect(body: &mut Body, normal: Point, restitution: f32) {
    let speed = body.velocity.x * normal.x + body.velocity.y * normal.y;
    if speed < 0.0 {
        body.velocity.x -= (1.0 + restitution) * speed * normal.x;
        body.velocity.y -= (1.0 + restitution) * speed * normal.y;
    }
}

fn circle(body: &mut Body, center: Point) -> bool {
    let dx = body.position.x - center.x;
    let dy = body.position.y - center.y;
    let distance = dx.hypot(dy);
    let radius = RADIUS + RIM_RADIUS;
    if distance >= radius {
        return false;
    }
    let normal = if distance > 0.001 {
        Point::new(dx / distance, dy / distance)
    } else {
        Point::new(0.0, -1.0)
    };
    body.position = Point::new(center.x + normal.x * radius, center.y + normal.y * radius);
    reflect(body, normal, 0.72);
    true
}

fn board(body: &mut Body, min: Point, max: Point) -> bool {
    let closest = Point::new(
        body.position.x.clamp(min.x, max.x),
        body.position.y.clamp(min.y, max.y),
    );
    let delta = Point::new(body.position.x - closest.x, body.position.y - closest.y);
    let distance = delta.x.hypot(delta.y);
    if distance >= RADIUS {
        return false;
    }
    if distance > 0.001 {
        let normal = Point::new(delta.x / distance, delta.y / distance);
        body.position = Point::new(closest.x + normal.x * RADIUS, closest.y + normal.y * RADIUS);
        reflect(body, normal, 0.75);
    } else {
        // A corner/overlap correction also handles the rare case of starting inside the board.
        let faces = [
            (body.position.x - min.x, Point::new(-1.0, 0.0)),
            (max.x - body.position.x, Point::new(1.0, 0.0)),
            (body.position.y - min.y, Point::new(0.0, -1.0)),
            (max.y - body.position.y, Point::new(0.0, 1.0)),
        ];
        let (depth, normal) = faces
            .into_iter()
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap();
        body.position.x += normal.x * (depth + RADIUS);
        body.position.y += normal.y * (depth + RADIUS);
        reflect(body, normal, 0.75);
    }
    true
}

pub fn crosses_rim(previous: Point, body: Body, hoop: Hoop) -> bool {
    if body.velocity.y <= 0.0 || previous.y >= hoop.center.y || body.position.y < hoop.center.y {
        return false;
    }
    let fraction = (hoop.center.y - previous.y) / (body.position.y - previous.y);
    let x = previous.x + (body.position.x - previous.x) * fraction;
    x > hoop.left().x + RADIUS + RIM_RADIUS && x < hoop.right().x - RADIUS - RIM_RADIUS
}

pub fn advance(body: &mut Body, hoop: Hoop, width: f32, height: f32, dt: f32) -> Contact {
    let mut result = Contact::default();
    // Keep each displacement below half a ball radius, even after long downward falls.
    let steps = ((body.velocity.x.hypot(body.velocity.y) + GRAVITY * dt) * dt / (RADIUS * 0.5))
        .ceil()
        .max(1.0) as u32;
    let dt = dt / steps as f32;
    for _ in 0..steps {
        let previous = body.position;
        body.position.x += body.velocity.x * dt;
        body.position.y += body.velocity.y * dt + 0.5 * GRAVITY * dt * dt;
        body.velocity.y += GRAVITY * dt;
        for (outside, normal) in [
            (body.position.x < RADIUS, Point::new(1.0, 0.0)),
            (body.position.x > width - RADIUS, Point::new(-1.0, 0.0)),
            (body.position.y > height - RADIUS, Point::new(0.0, -1.0)),
        ] {
            if outside {
                if normal.x != 0.0 {
                    body.position.x = body.position.x.clamp(RADIUS, width - RADIUS);
                }
                if normal.y < 0.0 {
                    body.position.y = height - RADIUS;
                }
                reflect(body, normal, if normal.y < 0.0 { 0.5 } else { 0.65 });
                if normal.y < 0.0 {
                    body.velocity.x *= 0.78;
                }
                result.collided = true;
            }
        }
        let (min, max) = hoop.board();
        result.collided |= board(body, min, max);
        result.collided |= circle(body, hoop.left());
        result.collided |= circle(body, hoop.right());
        result.scored |= crosses_rim(previous, *body, hoop);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn walls_board_and_rim_reflect_without_tunneling() {
        let hoop = Hoop::new(1200.0, 900.0);
        for (p, v, axis) in [
            (Point::new(25.0, 600.0), Point::new(-900.0, 0.0), 0),
            (Point::new(1175.0, 600.0), Point::new(900.0, 0.0), 0),
            (Point::new(600.0, 875.0), Point::new(0.0, 900.0), 1),
        ] {
            let mut body = Body {
                position: p,
                velocity: v,
            };
            assert!(advance(&mut body, hoop, 1200.0, 900.0, STEP).collided);
            assert!(if axis == 0 {
                body.velocity.x * v.x < 0.0
            } else {
                body.velocity.y * v.y < 0.0
            });
        }
        let (_, board_right) = hoop.board();
        let mut body = Body {
            position: Point::new(board_right.x + RADIUS + 2.0, hoop.center.y - 60.0),
            velocity: Point::new(-900.0, 0.0),
        };
        assert!(advance(&mut body, hoop, 1200.0, 900.0, STEP).collided);
        assert!(body.velocity.x > 0.0);
        let mut body = Body {
            position: Point::new(hoop.right().x, hoop.center.y - RADIUS - RIM_RADIUS - 2.0),
            velocity: Point::new(0.0, 3000.0),
        };
        let contact = advance(&mut body, hoop, 1200.0, 900.0, STEP);
        assert!(contact.collided && !contact.scored);
        assert!(body.velocity.y < 0.0);
    }
    #[test]
    fn bank_and_rim_bounces_can_still_score() {
        let hoop = Hoop::new(1200.0, 900.0);
        let (_, right) = hoop.board();
        for mut body in [
            Body {
                position: Point::new(right.x + RADIUS + 1.0, hoop.center.y - 85.0),
                velocity: Point::new(-140.0, 100.0),
            },
            Body {
                position: Point::new(
                    hoop.left().x + 12.0,
                    hoop.center.y - RADIUS - RIM_RADIUS - 2.0,
                ),
                velocity: Point::new(80.0, 250.0),
            },
        ] {
            let mut collided = false;
            let mut scored = false;
            for _ in 0..240 {
                let contact = advance(&mut body, hoop, 1200.0, 900.0, STEP);
                collided |= contact.collided;
                if contact.scored {
                    assert!(collided);
                    scored = true;
                    break;
                }
            }
            assert!(
                scored,
                "a valid bounce shot should score: {:?}",
                body.position
            );
        }
    }

    #[test]
    fn only_downward_clear_crossings_score() {
        let hoop = Hoop::new(1200.0, 900.0);
        let above = Point::new(hoop.center.x, hoop.center.y - 5.0);
        let below = Point::new(hoop.center.x, hoop.center.y + 5.0);
        assert!(crosses_rim(
            above,
            Body {
                position: below,
                velocity: Point::new(0.0, 100.0)
            },
            hoop
        ));
        assert!(!crosses_rim(
            below,
            Body {
                position: above,
                velocity: Point::new(0.0, -100.0)
            },
            hoop
        ));
        assert!(!crosses_rim(
            Point::new(hoop.left().x, above.y),
            Body {
                position: Point::new(hoop.left().x, below.y),
                velocity: Point::new(0.0, 100.0)
            },
            hoop
        ));
    }
}
