use crate::shared::{
    Icon, Point, Primitive,
    language::{Language, Text},
    random::Random,
};
use std::sync::Arc;

const STEP: f32 = 1.0 / 240.0;
const GRAVITY: f32 = 650.0;
const TEMPLATE_COUNT: u32 = 8;
fn add(a: Point, b: Point) -> Point {
    Point::new(a.x + b.x, a.y + b.y)
}
fn sub(a: Point, b: Point) -> Point {
    Point::new(a.x - b.x, a.y - b.y)
}
fn mul(a: Point, n: f32) -> Point {
    Point::new(a.x * n, a.y * n)
}
fn dot(a: Point, b: Point) -> f32 {
    a.x * b.x + a.y * b.y
}
fn cross(a: Point, b: Point) -> f32 {
    a.x * b.y - a.y * b.x
}
fn length(a: Point) -> f32 {
    a.x.hypot(a.y)
}
fn rotate(p: Point, a: f32) -> Point {
    let (s, c) = a.sin_cos();
    Point::new(c * p.x - s * p.y, s * p.x + c * p.y)
}
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Bird,
    Pig,
    Block,
    Ground,
}
#[derive(Clone)]
struct Body {
    kind: Kind,
    p: Point,
    v: Point,
    half: Point,
    angle: f32,
    spin: f32,
    inv_mass: f32,
    inv_inertia: f32,
    live: bool,
}
impl Body {
    fn new(kind: Kind, p: Point, half: Point) -> Self {
        let mass = match kind {
            Kind::Ground => 0.0,
            Kind::Bird => 3.0,
            Kind::Pig => 0.8,
            Kind::Block => (half.x * half.y / 400.0).max(0.6),
        };
        let inertia = if kind == Kind::Block {
            mass * (half.x * half.x + half.y * half.y) / 3.0
        } else {
            mass * half.x * half.x * 0.5
        };
        Self {
            kind,
            p,
            v: Point::default(),
            half,
            angle: 0.0,
            spin: 0.0,
            inv_mass: if mass > 0.0 { 1.0 / mass } else { 0.0 },
            inv_inertia: if inertia > 0.0 { 1.0 / inertia } else { 0.0 },
            live: true,
        }
    }
    fn round(&self) -> bool {
        matches!(self.kind, Kind::Bird | Kind::Pig)
    }
    fn vertices(&self) -> [Point; 4] {
        [
            Point::new(-self.half.x, -self.half.y),
            Point::new(-self.half.x, self.half.y),
            Point::new(self.half.x, -self.half.y),
            Point::new(self.half.x, self.half.y),
        ]
        .map(|p| add(self.p, rotate(p, self.angle)))
    }
    fn extent(&self, n: Point) -> f32 {
        if self.round() {
            self.half.x
        } else {
            let n = rotate(n, -self.angle);
            n.x.abs() * self.half.x + n.y.abs() * self.half.y
        }
    }
    fn support(&self, n: Point) -> Point {
        if self.round() {
            return add(self.p, mul(n, self.half.x));
        }
        let v = self.vertices();
        let best = v
            .iter()
            .map(|p| dot(*p, n))
            .fold(f32::NEG_INFINITY, f32::max);
        let mut p = Point::default();
        let mut count = 0.0;
        for vertex in v {
            if best - dot(vertex, n) < 0.01 {
                p = add(p, vertex);
                count += 1.0;
            }
        }
        mul(p, 1.0 / count)
    }
}
// SAT with a closest-vertex axis for circle/box contacts. The normal points a -> b.
fn contact(a: &Body, b: &Body) -> Option<(Point, f32, Point)> {
    if !a.live || !b.live {
        return None;
    }
    let d = sub(b.p, a.p);
    if length(d) > length(a.half) + length(b.half) {
        return None;
    }
    let mut axes = [Point::default(); 5];
    let mut axis_count = 0;
    for body in [a, b] {
        if !body.round() {
            axes[axis_count] = rotate(Point::new(1.0, 0.0), body.angle);
            axes[axis_count + 1] = rotate(Point::new(0.0, 1.0), body.angle);
            axis_count += 2;
        }
    }
    if a.round() && b.round() {
        axes[axis_count] = d;
        axis_count += 1;
    } else if a.round() || b.round() {
        let (circle, rect) = if a.round() { (a, b) } else { (b, a) };
        let vertex = rect
            .vertices()
            .into_iter()
            .min_by(|x, y| x.distance(circle.p).total_cmp(&y.distance(circle.p)))
            .unwrap();
        axes[axis_count] = sub(vertex, circle.p);
        axis_count += 1;
    }
    let mut depth = f32::INFINITY;
    let mut normal = Point::new(0.0, 1.0);
    for &axis in &axes[..axis_count] {
        let len = length(axis);
        if len < 0.001 {
            continue;
        }
        let n = mul(axis, 1.0 / len);
        let overlap = a.extent(n) + b.extent(n) - dot(d, n).abs();
        if overlap <= 0.0 {
            return None;
        }
        if overlap < depth {
            depth = overlap;
            normal = mul(n, if dot(d, n) < 0.0 { -1.0 } else { 1.0 });
        }
    }
    let tangent = Point::new(-normal.y, normal.x);
    let amin = dot(a.p, tangent) - a.extent(tangent);
    let amax = dot(a.p, tangent) + a.extent(tangent);
    let bmin = dot(b.p, tangent) - b.extent(tangent);
    let bmax = dot(b.p, tangent) + b.extent(tangent);
    let vertex_contact = |body: &Body, direction: Point| {
        if body.round() {
            return true;
        }
        let axis = rotate(direction, -body.angle);
        axis.x.abs() > 0.001 && axis.y.abs() > 0.001
    };
    let along = if vertex_contact(a, normal) {
        dot(a.support(normal), tangent)
    } else if vertex_contact(b, mul(normal, -1.0)) {
        dot(b.support(mul(normal, -1.0)), tangent)
    } else {
        (amin.max(bmin) + amax.min(bmax)) * 0.5
    };
    let across = (dot(a.support(normal), normal) + dot(b.support(mul(normal, -1.0)), normal)) * 0.5;
    let point = add(mul(tangent, along), mul(normal, across));
    Some((normal, depth, point))
}
fn collide(a: &mut Body, b: &mut Body) -> f32 {
    let Some((n, depth, p)) = contact(a, b) else {
        return 0.0;
    };
    let total = a.inv_mass + b.inv_mass;
    if total == 0.0 {
        return 0.0;
    }
    let correction = mul(n, (depth - 0.02).max(0.0) * 0.65 / total);
    a.p = sub(a.p, mul(correction, a.inv_mass));
    b.p = add(b.p, mul(correction, b.inv_mass));
    let ra = sub(p, a.p);
    let rb = sub(p, b.p);
    let av = add(a.v, Point::new(-a.spin * ra.y, a.spin * ra.x));
    let bv = add(b.v, Point::new(-b.spin * rb.y, b.spin * rb.x));
    let relative = sub(bv, av);
    let approach = dot(relative, n);
    if approach >= 0.0 {
        return 0.0;
    }
    let denominator =
        total + cross(ra, n).powi(2) * a.inv_inertia + cross(rb, n).powi(2) * b.inv_inertia;
    let j = -(1.0 + if approach < -80.0 { 0.15 } else { 0.0 }) * approach / denominator;
    let tangent = Point::new(-n.y, n.x);
    let jt = (-dot(relative, tangent)
        / (total
            + cross(ra, tangent).powi(2) * a.inv_inertia
            + cross(rb, tangent).powi(2) * b.inv_inertia))
        .clamp(-j * 0.65, j * 0.65);
    let impulse = add(mul(n, j), mul(tangent, jt));
    a.v = sub(a.v, mul(impulse, a.inv_mass));
    b.v = add(b.v, mul(impulse, b.inv_mass));
    a.spin -= cross(ra, impulse) * a.inv_inertia;
    b.spin += cross(rb, impulse) * b.inv_inertia;
    -approach
}
#[derive(Clone)]
struct Snapshot {
    bodies: Vec<Body>,
    shots: u8,
    score: u32,
}
pub struct Game {
    width: f32,
    height: f32,
    bodies: Vec<Body>,
    anchor: Point,
    drag: Option<Point>,
    shots: u8,
    flying: bool,
    time: f32,
    accumulator: f32,
    snapshot: Option<Snapshot>,
    rng: Random,
    art: u32,
    pub score: u32,
}
impl Game {
    pub fn new(w: f32, h: f32) -> Self {
        let mut g = Self {
            width: w,
            height: h,
            bodies: vec![],
            anchor: Point::default(),
            drag: None,
            shots: 0,
            flying: false,
            time: 0.0,
            accumulator: 0.0,
            snapshot: None,
            rng: Random::fresh(),
            art: 0,
            score: 0,
        };
        g.level();
        g
    }
    fn scale(&self) -> f32 {
        (self.width / 1280.0)
            .min(self.height / 720.0)
            .clamp(0.25, 1.5)
    }
    fn level(&mut self) {
        let template = self.rng.next() % TEMPLATE_COUNT;
        self.level_with_template(template);
    }
    fn level_with_template(&mut self, template: u32) {
        let s = self.scale();
        let floor = self.height * (0.72 + self.rng.signed() * 0.035);
        self.anchor = Point::new(
            self.width * 0.16,
            floor - (105.0 + self.rng.signed() * 25.0) * s,
        );
        self.bodies = vec![Body::new(
            Kind::Ground,
            Point::new(self.width / 2.0, floor + 50.0 * s),
            Point::new(self.width, 50.0 * s),
        )];
        let rows = 2 + (self.rng.next() % 3) as usize;
        // Keep launch range bounded even on ultrawide desktops.
        let x = (self.anchor.x + (560.0 + (self.rng.signed() + 1.0) * 90.0) * s)
            .min(self.width - 150.0 * s);
        let mut block = |dx: f32, y: f32, w: f32, h: f32| {
            self.bodies.push(Body::new(
                Kind::Block,
                Point::new(x + dx * s, floor - y * s),
                Point::new(w * s / 2.0, h * s / 2.0),
            ))
        };
        match template {
            0 => {
                for row in 0..rows {
                    block(0.0, 16.0 + 32.0 * row as f32, 32.0, 32.0);
                }
            }
            1 => {
                for row in 0..rows {
                    for dx in [-48.0, 48.0] {
                        block(dx, 16.0 + 32.0 * row as f32, 32.0, 32.0);
                    }
                }
                block(0.0, rows as f32 * 32.0 + 10.0, 128.0, 20.0);
            }
            2 => {
                for col in 0..3 {
                    for row in 0..=col {
                        block(
                            (col as f32 - 1.0) * 34.0,
                            16.0 + row as f32 * 32.0,
                            32.0,
                            32.0,
                        );
                    }
                }
            }
            3 => {
                block(-45.0, 48.0, 24.0, 96.0);
                block(45.0, 48.0, 24.0, 96.0);
                block(0.0, 106.0, 116.0, 20.0);
            }
            4 => {
                // Sheltered house: three pigs below a loaded roof.
                for dx in [-56.0, 56.0] {
                    block(dx, 48.0, 24.0, 96.0);
                }
                block(0.0, 108.0, 144.0, 24.0);
                for dx in [-40.0, 0.0, 40.0] {
                    block(dx, 136.0, 32.0, 32.0);
                }
            }
            5 => {
                // Two storeys, with pigs in the lower cells and upper room.
                for dx in [-64.0, 0.0, 64.0] {
                    block(dx, 32.0, 20.0, 64.0);
                }
                block(0.0, 72.0, 148.0, 16.0);
                for dx in [-64.0, 64.0] {
                    block(dx, 112.0, 20.0, 64.0);
                }
                block(0.0, 152.0, 148.0, 16.0);
            }
            6 => {
                // Low bunker: all targets shelter beneath one heavy roof.
                for dx in [-80.0, 80.0] {
                    block(dx, 32.0, 32.0, 64.0);
                }
                block(0.0, 80.0, 192.0, 32.0);
            }
            _ => {
                // Row houses: three protected cells and a shared roof.
                for dx in [-96.0, -32.0, 32.0, 96.0] {
                    block(dx, 40.0, 16.0, 80.0);
                }
                block(0.0, 90.0, 240.0, 20.0);
            }
        }
        let count = 3 + (self.rng.next() % 3) as usize;
        let slots: Vec<(f32, f32)> = match template {
            0 => vec![
                (0.0, rows as f32 * 32.0 + 12.0),
                (-100.0, 12.0),
                (100.0, 12.0),
                (-134.0, 12.0),
                (134.0, 12.0),
            ],
            1 => vec![
                (0.0, 12.0),
                (0.0, rows as f32 * 32.0 + 32.0),
                (-100.0, 12.0),
                (100.0, 12.0),
                (-134.0, 12.0),
            ],
            2 => vec![
                (34.0, 108.0),
                (-100.0, 12.0),
                (100.0, 12.0),
                (-134.0, 12.0),
                (134.0, 12.0),
            ],
            3 => vec![
                (0.0, 12.0),
                (-100.0, 12.0),
                (100.0, 12.0),
                (-134.0, 12.0),
                (134.0, 12.0),
            ],
            4 => vec![
                (-28.0, 12.0),
                (0.0, 12.0),
                (28.0, 12.0),
                (-112.0, 12.0),
                (112.0, 12.0),
            ],
            5 => vec![
                (-32.0, 12.0),
                (32.0, 12.0),
                (0.0, 92.0),
                (-32.0, 92.0),
                (32.0, 92.0),
            ],
            6 => (0..count)
                .map(|i| ((i as f32 - (count - 1) as f32 * 0.5) * 24.0, 12.0))
                .collect(),
            _ => vec![
                (-64.0, 12.0),
                (0.0, 12.0),
                (64.0, 12.0),
                (-48.0, 112.0),
                (48.0, 112.0),
            ],
        };
        for (dx, y) in slots.into_iter().take(count) {
            self.bodies.push(Body::new(
                Kind::Pig,
                Point::new(x + dx * s, floor - y * s),
                Point::new(12.0 * s, 12.0 * s),
            ));
        }
        // Settle the template before play, with damage disabled. Idle has no timer.
        for _ in 0..180 {
            self.step(false);
        }
        for b in &mut self.bodies {
            b.v = Point::default();
            b.spin = 0.0;
        }
        self.art = self.rng.next();
        self.shots = 0;
        self.score = 0;
        self.drag = None;
        self.flying = false;
        self.snapshot = None;
        self.accumulator = 0.0;
        self.bird();
    }
    fn bird(&mut self) {
        self.bodies.retain(|b| b.kind != Kind::Bird);
        let r = 15.0 * self.scale();
        self.bodies
            .push(Body::new(Kind::Bird, self.anchor, Point::new(r, r)));
    }
    fn pigs(&self) -> usize {
        self.bodies
            .iter()
            .filter(|b| b.kind == Kind::Pig && b.live)
            .count()
    }
    pub fn dimensions(&self) -> (f32, f32) {
        (self.width, self.height)
    }
    pub fn resize(&mut self, w: f32, h: f32) {
        if self.dimensions() != (w, h) {
            self.width = w;
            self.height = h;
            self.level();
        } else {
            self.hide();
        }
    }
    pub fn restart(&mut self) {
        self.level();
    }
    pub fn needs_tick(&self) -> bool {
        self.flying
    }
    pub fn begin(&mut self, p: Point) -> bool {
        if self.flying || p.distance(self.anchor) > 24.0 * self.scale() {
            return false;
        }
        self.drag = Some(self.anchor);
        true
    }
    pub fn aim(&mut self, p: Point) -> bool {
        if self.drag.is_none() {
            return false;
        }
        let delta = sub(p, self.anchor);
        let max = 110.0 * self.scale();
        self.drag = Some(add(self.anchor, mul(delta, max / length(delta).max(max))));
        true
    }
    fn launch(&self) -> Point {
        mul(sub(self.anchor, self.drag.unwrap_or(self.anchor)), 7.5)
    }
    pub fn release(&mut self) {
        if self.drag.is_none() {
            return;
        }
        let v = self.launch();
        if length(v) < 20.0 * self.scale() {
            self.cancel();
            return;
        }
        self.snapshot = Some(Snapshot {
            bodies: self.bodies.clone(),
            shots: self.shots,
            score: self.score,
        });
        let bird = self.bodies.last_mut().unwrap();
        bird.p = self.drag.take().unwrap();
        bird.v = v;
        self.shots += 1;
        self.flying = true;
        self.time = 0.0;
        self.accumulator = 0.0;
    }
    pub fn cancel(&mut self) -> bool {
        self.drag.take().is_some()
    }
    pub fn hide(&mut self) {
        self.cancel();
        if let Some(old) = self.snapshot.take() {
            self.bodies = old.bodies;
            self.shots = old.shots;
            self.score = old.score;
        }
        self.flying = false;
        self.accumulator = 0.0;
    }
    fn step(&mut self, damage: bool) {
        let s = self.scale();
        for b in &mut self.bodies {
            if b.live && b.inv_mass > 0.0 {
                b.v.y += GRAVITY * s * STEP;
                b.p = add(b.p, mul(b.v, STEP));
                b.angle += b.spin * STEP;
                b.spin *= 0.998;
            }
        }
        for _ in 0..8 {
            for i in 0..self.bodies.len() {
                for j in i + 1..self.bodies.len() {
                    let (a, b) = self.bodies.split_at_mut(j);
                    let a = &mut a[i];
                    let b = &mut b[0];
                    let impact = collide(a, b);
                    if damage && impact > 85.0 * s {
                        for body in [a, b] {
                            if body.kind == Kind::Pig && body.live {
                                body.live = false;
                                self.score += 1;
                            }
                        }
                    }
                }
            }
        }
        for b in &mut self.bodies {
            if b.live
                && (b.p.x < -100.0 * s
                    || b.p.x > self.width + 100.0 * s
                    || b.p.y > self.height + 100.0 * s)
            {
                if b.kind == Kind::Pig {
                    self.score += 1;
                }
                b.live = false;
            }
        }
    }
    pub fn update(&mut self, dt: f32) {
        if !self.flying {
            return;
        }
        let elapsed = dt.max(0.0);
        self.time += elapsed;
        // A delayed frame must not postpone the three-second handoff. Bound only
        // the catch-up simulation; pause does not call update, so it freezes time.
        self.accumulator += elapsed.min(0.25);
        while self.accumulator >= STEP {
            self.accumulator -= STEP;
            self.step(true);
            if self.pigs() == 0 {
                self.level();
                return;
            }
        }
        if self.time >= 3.0 - 0.0001 {
            for body in &mut self.bodies {
                body.v = Point::default();
                body.spin = 0.0;
            }
            self.flying = false;
            self.snapshot = None;
            self.accumulator = 0.0;
            if self.shots >= 3 {
                self.level();
            } else {
                self.bird();
            }
        }
    }
    pub fn scenery(&self, _language: Language) -> Vec<Primitive> {
        vec![]
    }
    fn draw_sling(&self, out: &mut Vec<Primitive>, icons: &[Arc<Icon>]) {
        let s = self.scale();
        let image = icons.get((self.art as usize + 2) % icons.len().max(1));
        for (x, y) in [
            (-24.0, 0.0),
            (-16.0, 18.0),
            (-8.0, 34.0),
            (8.0, 34.0),
            (16.0, 18.0),
            (24.0, 0.0),
            (0.0, 50.0),
            (0.0, 66.0),
        ] {
            let center = add(self.anchor, Point::new(x * s, y * s));
            if let Some(image) = image {
                out.push(Primitive::Sprite {
                    center,
                    size: Point::new(18.0 * s, 18.0 * s),
                    angle: 0.0,
                    opacity: 1.0,
                    image: image.clone(),
                });
            } else {
                out.push(Primitive::Circle {
                    center,
                    radius: 8.0 * s,
                    color: 0xffb8a080,
                    width: 0.0,
                });
            }
        }
        let pouch = self.drag.unwrap_or(self.anchor);
        for x in [-24.0, 24.0] {
            out.push(Primitive::Line {
                from: add(self.anchor, Point::new(x * s, 0.0)),
                to: pouch,
                color: 0xffc5aa87,
                width: 2.0 * s,
            });
        }
    }
    pub fn objects(&self, icons: &[Arc<Icon>], language: Language) -> Vec<Primitive> {
        let mut out = vec![];
        let s = self.scale();
        self.draw_sling(&mut out, icons);
        // Targets are inside the structure, not painted over fallen beams. The
        // bird is last so its pouch remains readable over the launcher frame.
        for b in self
            .bodies
            .iter()
            .filter(|b| b.kind == Kind::Pig)
            .chain(self.bodies.iter().filter(|b| b.kind == Kind::Block))
            .chain(self.bodies.iter().filter(|b| b.kind == Kind::Bird))
        {
            if !b.live || b.kind == Kind::Ground {
                continue;
            }
            let p = if b.kind == Kind::Bird && !self.flying {
                self.drag.unwrap_or(b.p)
            } else {
                b.p
            };
            if b.kind == Kind::Bird {
                out.push(Primitive::Circle {
                    center: p,
                    radius: b.half.x,
                    color: 0x01000000,
                    width: 0.0,
                });
            }
            let role = match b.kind {
                Kind::Bird => 0,
                Kind::Pig => 1,
                _ => 2,
            };
            let color = [0xffe5a064, 0xff8dcf88, 0xffaab4c8][role];
            if let Some(image) = icons.get((self.art as usize + role) % icons.len().max(1)) {
                // Repeated square icons keep beams readable without distorting artwork.
                let nx = (b.half.x * 2.0 / (32.0 * s)).ceil().max(1.0) as usize;
                let ny = (b.half.y * 2.0 / (32.0 * s)).ceil().max(1.0) as usize;
                for y in 0..ny {
                    for x in 0..nx {
                        let cell =
                            Point::new(b.half.x * 2.0 / nx as f32, b.half.y * 2.0 / ny as f32);
                        let offset = Point::new(
                            -b.half.x + (x as f32 + 0.5) * cell.x,
                            -b.half.y + (y as f32 + 0.5) * cell.y,
                        );
                        out.push(Primitive::Sprite {
                            center: add(p, rotate(offset, b.angle)),
                            size: cell,
                            angle: b.angle,
                            opacity: 1.0,
                            image: image.clone(),
                        });
                    }
                }
            } else if b.round() {
                out.push(Primitive::Circle {
                    center: p,
                    radius: b.half.x,
                    color,
                    width: 0.0,
                });
            } else {
                let vertices = b.vertices();
                for (a, c) in [(0, 1), (1, 3), (3, 2), (2, 0)] {
                    out.push(Primitive::Line {
                        from: vertices[a],
                        to: vertices[c],
                        color,
                        width: 3.0 * s,
                    });
                }
            }
            if icons.len() < 3 || b.kind == Kind::Pig {
                out.push(Primitive::Circle {
                    center: add(p, Point::new(b.half.x, -b.half.y)),
                    radius: 3.0 * s,
                    color,
                    width: 0.0,
                });
            }
        }
        if let Some(p) = self.drag {
            let v = self.launch();
            for i in 1..=14 {
                let t = i as f32 * 0.055;
                out.push(Primitive::Circle {
                    center: add(
                        add(p, mul(v, t)),
                        Point::new(0.0, 0.5 * GRAVITY * s * t * t),
                    ),
                    radius: 1.5 * s,
                    color: 0xffb8bcc4,
                    width: 0.0,
                });
            }
        }
        out.push(Primitive::Text {
            at: Point::new(64.0, 16.0),
            text: language.format(Text::AngryBirdsProgress, &[&(3 - self.shots), &self.pigs()]),
            size: 16.0,
        });
        out
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn buildings_settle_and_rounds_restart_or_rollback() {
        for template in 0..TEMPLATE_COUNT {
            let seed = template as u64 + 1;
            let mut g = Game::new(1280.0, 720.0);
            g.rng = Random::new(seed);
            g.level_with_template(template);
            let pigs = g.pigs();
            assert!((3..=5).contains(&pigs));
            assert!(!g.needs_tick());
            let floor = g.bodies[0].p.y - g.bodies[0].half.y;
            assert!(floor < g.height * 0.76 && g.anchor.y < g.height * 0.66);
            assert!(g.anchor.y + 75.0 * g.scale() <= floor);
            if template >= 4 {
                let sheltered = g
                    .bodies
                    .iter()
                    .filter(|b| b.kind == Kind::Pig)
                    .filter(|pig| {
                        g.bodies.iter().any(|roof| {
                            roof.kind == Kind::Block
                                && roof.half.x > roof.half.y
                                && roof.p.y + roof.half.y < pig.p.y - pig.half.y
                                && (roof.p.x - pig.p.x).abs() < roof.half.x - pig.half.x
                        })
                    })
                    .count();
                assert!(
                    sheltered >= 3,
                    "template {template} must shelter at least three pigs"
                );
            }
            let before: Vec<_> = g.bodies.iter().map(|b| b.p).collect();
            for _ in 0..240 {
                g.step(false);
            }
            assert_eq!(g.pigs(), pigs);
            for (i, (b, p)) in g.bodies.iter().zip(before).enumerate() {
                assert!(
                    b.kind == Kind::Bird || b.p.distance(p) < 5.0,
                    "seed {seed}, body {i}: {:?} -> {:?}, angle {}",
                    p,
                    b.p,
                    b.angle
                );
            }
            g.bird();
            for shot in 0..3 {
                assert!(g.begin(g.anchor));
                g.aim(add(g.anchor, Point::new(50.0, 0.0)));
                g.release();
                if shot == 0 {
                    g.update(0.1);
                    g.hide();
                    assert_eq!(g.shots, 0);
                    assert!(g.begin(g.anchor));
                    g.aim(add(g.anchor, Point::new(50.0, 0.0)));
                    g.release();
                }
                for _ in 0..359 {
                    g.update(1.0 / 120.0);
                }
                assert!(g.needs_tick());
                g.update(1.0 / 120.0);
                assert!(!g.needs_tick());
                assert!(
                    g.bodies
                        .iter()
                        .all(|b| b.v == Point::default() && b.spin == 0.0)
                );
            }
            assert_eq!(g.shots, 0);
            assert!((3..=5).contains(&g.pigs()));
            assert!(g.begin(g.anchor));
            g.cancel();
            g.restart();
            assert!(g.begin(g.anchor));
            g.aim(add(g.anchor, Point::new(50.0, 0.0)));
            g.release();
            g.update(3.1);
            assert!(!g.needs_tick() && g.shots == 1);
            assert!(g.begin(g.anchor));
            g.aim(add(g.anchor, Point::new(50.0, 0.0)));
            g.release();
            for b in &mut g.bodies {
                if b.kind == Kind::Pig {
                    b.live = false;
                }
            }
            g.update(STEP);
            assert!(!g.needs_tick() && g.shots == 0 && g.pigs() >= 3);
        }
    }
}
