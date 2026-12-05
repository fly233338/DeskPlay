use crate::shared::language::{Language, Text};
use crate::shared::{Icon, Point, Primitive, random::Random, settings::Difficulty};
use std::sync::Arc;
const STEP: f32 = 1.0 / 120.0;
fn add(a: Point, b: Point) -> Point {
    Point::new(a.x + b.x, a.y + b.y)
}
fn sub(a: Point, b: Point) -> Point {
    Point::new(a.x - b.x, a.y - b.y)
}
fn mul(a: Point, k: f32) -> Point {
    Point::new(a.x * k, a.y * k)
}
fn dot(a: Point, b: Point) -> f32 {
    a.x * b.x + a.y * b.y
}
fn length(a: Point) -> f32 {
    a.x.hypot(a.y)
}
/// First contact of two moving circles, including initial overlap when approaching.
fn sweep(p: Point, v: Point, r: f32, limit: f32) -> Option<f32> {
    let c = dot(p, p) - r * r;
    let approach = dot(p, v);
    if c <= 0.0 {
        return (approach < 0.0).then_some(0.0);
    }
    let a = dot(v, v);
    let disc = approach * approach - a * c;
    if a < 0.001 || approach >= 0.0 || disc < 0.0 {
        return None;
    }
    let t = (-approach - disc.sqrt()) / a;
    (t >= 0.0 && t <= limit).then_some(t)
}
// Rounded flat paddle: a horizontal segment in field coordinates, rotated on screen.
fn sweep_paddle(p: Point, v: Point, half: f32, radius: f32, limit: f32) -> Option<(f32, Point)> {
    let mut result = None;
    let mut best = limit;
    let nearest = Point::new(p.x.clamp(-half, half), 0.0);
    let delta = sub(p, nearest);
    let distance = length(delta);
    if distance < radius && distance > 0.001 && dot(delta, v) < 0.0 {
        return Some((0.0, mul(delta, 1.0 / distance)));
    }
    for side in [-1.0, 1.0] {
        if v.y * side < 0.0 {
            let t = (side * radius - p.y) / v.y;
            let x = p.x + v.x * t;
            if t >= 0.0 && t <= best && x.abs() <= half {
                best = t;
                result = Some((t, Point::new(0.0, side)));
            }
        }
    }
    for x in [-half, half] {
        let relative = sub(p, Point::new(x, 0.0));
        if let Some(t) = sweep(relative, v, radius, best) {
            let normal = add(relative, mul(v, t));
            let d = length(normal).max(0.001);
            best = t;
            result = Some((t, mul(normal, 1.0 / d)));
        }
    }
    result
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SceneKey {
    scores: [u32; 2],
    played: u32,
    live: bool,
}
pub struct Game {
    width: f32,
    height: f32,
    puck: Point,
    velocity: Point,
    paddles: [Point; 2],
    target: Point,
    dragging: bool,
    pub scores: [u32; 2],
    pub played: u32,
    live: bool,
    wait: f32,
    stalled: f32,
    accumulator: f32,
    difficulty: Difficulty,
    pending: Difficulty,
    rng: Random,
    ai_target: Point,
    ai_clock: f32,
    defending: bool,
    mistake_time: f32,
    mistake_cooldown: f32,
}
impl Game {
    pub fn new(width: f32, height: f32) -> Self {
        // Simulate in attack-axis coordinates; rotate only at the input/render boundary.
        let (width, height) = (height, width);
        let mut g = Self {
            width,
            height,
            puck: Point::default(),
            velocity: Point::default(),
            paddles: [Point::default(); 2],
            target: Point::default(),
            dragging: false,
            scores: [0; 2],
            played: 0,
            live: false,
            wait: 0.0,
            stalled: 0.0,
            accumulator: 0.0,
            difficulty: Difficulty::Normal,
            pending: Difficulty::Normal,
            rng: Random::fresh(),
            ai_target: Point::default(),
            ai_clock: 0.0,
            defending: false,
            mistake_time: 0.0,
            mistake_cooldown: 0.0,
        };
        g.serve();
        g
    }
    fn scale(&self) -> f32 {
        (self.height / 720.0)
            .min(self.width / 700.0)
            .clamp(0.2, 1.5)
    }
    fn area(&self) -> (f32, f32, f32, f32) {
        let s = self.scale();
        (
            self.width * 0.5 - 240.0 * s,
            self.width * 0.5 + 240.0 * s,
            72.0 * s,
            self.height - 35.0 * s,
        )
    }
    fn radii(&self) -> (f32, f32) {
        (12.0 * self.scale(), 32.0 * self.scale())
    }
    fn post_radius(&self) -> f32 {
        12.0 * self.scale()
    }
    fn goal(&self) -> (f32, f32) {
        (
            self.width * 0.5 - 65.0 * self.scale() - self.post_radius(),
            self.width * 0.5 + 65.0 * self.scale() + self.post_radius(),
        )
    }
    fn serve(&mut self) {
        let (_, _, top, bottom) = self.area();
        let s = self.scale();
        self.paddles = [
            Point::new(self.width * 0.5, bottom - 65.0 * s),
            Point::new(self.width * 0.5, top + 65.0 * s),
        ];
        self.puck = Point::new(
            self.width * 0.5,
            if self.played.is_multiple_of(2) {
                bottom - 200.0 * s
            } else {
                top + 200.0 * s
            },
        );
        self.velocity = Point::default();
        self.target = self.paddles[0];
        self.ai_target = self.paddles[1];
        self.dragging = false;
        self.live = false;
        self.wait = 0.0;
        self.stalled = 0.0;
        self.accumulator = 0.0;
        self.ai_clock = 0.0;
        self.defending = false;
        self.mistake_time = 0.0;
        self.difficulty = self.pending;
    }
    pub fn configure(&mut self, difficulty: Difficulty) {
        self.pending = difficulty;
        if !self.live && self.wait == 0.0 {
            self.difficulty = difficulty;
        }
    }
    pub fn begin(&mut self, p: Point) -> bool {
        let p = self.screen_to_field(p);
        if self.played >= 10 || {
            let d = sub(p, self.paddles[0]);
            length(Point::new((d.x.abs() - 26.0 * self.scale()).max(0.0), d.y))
                > 6.0 * self.scale() + 8.0
        } {
            return false;
        }
        self.dragging = true;
        self.target = self.clamp_paddle(p, 0);
        true
    }
    pub fn aim(&mut self, p: Point) -> bool {
        let p = self.screen_to_field(p);
        if !self.dragging {
            return false;
        }
        self.target = self.clamp_paddle(p, 0);
        // The simulation timer owns rendering; mouse packets only update the target.
        false
    }
    pub fn release(&mut self) {
        self.dragging = false;
        self.target = self.paddles[0];
    }
    pub fn cancel(&mut self) -> bool {
        let was = self.dragging;
        self.release();
        was
    }
    pub fn hide(&mut self) {
        if self.played < 10 {
            self.serve();
        } else {
            self.cancel();
        }
    }
    pub fn needs_tick(&self) -> bool {
        self.played < 10 && (self.live || self.dragging || !self.played.is_multiple_of(2))
    }
    fn clamp_paddle(&self, p: Point, side: usize) -> Point {
        let (l, r, t, b) = self.area();
        let radius = self.radii().1;
        let mid = (t + b) * 0.5;
        Point::new(
            p.x.clamp(l + radius, r - radius),
            if side == 0 {
                p.y.clamp(mid + 6.0 * self.scale(), b - 6.0 * self.scale())
            } else {
                p.y.clamp(t + 6.0 * self.scale(), mid - 6.0 * self.scale())
            },
        )
    }
    fn ai(&mut self) {
        let s = self.scale();
        let (_, _, top, bottom) = self.area();
        let mid = (top + bottom) * 0.5;
        let (delay, predict, error) = match self.difficulty {
            Difficulty::Easy => (0.48, 0.0, 90.0),
            Difficulty::Normal => (0.36, 0.05, 65.0),
            Difficulty::Hard => (0.24, 0.12, 40.0),
        };
        self.mistake_cooldown = (self.mistake_cooldown - STEP).max(0.0);
        self.mistake_time = (self.mistake_time - STEP).max(0.0);
        let incoming = self.live && self.velocity.y < -18.0 * s;
        if incoming && !self.defending && self.mistake_cooldown == 0.0 && self.rng.next() % 100 < 8
        {
            self.mistake_time = 0.25 + (self.rng.signed() + 1.0) * 0.075;
            self.mistake_cooldown = 3.0;
        }
        self.defending = incoming;
        if self.mistake_time > 0.0 {
            self.ai_target = self.paddles[1];
            return;
        }
        self.ai_clock -= STEP;
        if self.ai_clock > 0.0 {
            return;
        }
        self.ai_clock = delay;
        let noise = self.rng.signed() * error * s;
        let mut target = Point::new(self.width * 0.5 + noise, top + 75.0 * s);
        if !self.live && !self.played.is_multiple_of(2) {
            if self.wait >= 0.55 {
                target = Point::new(self.puck.x + noise * 0.3, self.puck.y + 45.0 * s);
            }
        } else if self.puck.y < mid + 50.0 * s {
            let predicted = add(self.puck, mul(self.velocity, predict));
            target = Point::new(predicted.x + noise, predicted.y - 8.0 * s);
            if self.velocity.y >= 0.0 || length(self.velocity) < 80.0 * s {
                target = Point::new(self.puck.x + noise * 0.4, self.puck.y + 35.0 * s);
            }
        } else if self.velocity.y < 0.0 {
            target.x = self.puck.x + self.velocity.x * predict + noise;
        }
        self.ai_target = self.clamp_paddle(target, 1);
    }
    fn paddle_velocity(&self, side: usize, target: Point) -> Point {
        let delta = sub(target, self.paddles[side]);
        let speed = if side == 0 {
            1000.0
        } else {
            match self.difficulty {
                Difficulty::Easy => 220.0,
                Difficulty::Normal => 320.0,
                Difficulty::Hard => 500.0,
            }
        } * self.scale();
        let d = length(delta);
        if d < 0.001 {
            Point::default()
        } else {
            mul(delta, (speed.min(d / STEP)) / d)
        }
    }
    fn physics(&mut self, pv: [Point; 2]) -> Option<usize> {
        let (l, r, t, b) = self.area();
        let (pr, _) = self.radii();
        let (gl, gr) = self.goal();
        let mut remain = STEP;
        // Advance to the earliest contact, then sweep the remainder with reflected velocity.
        for _ in 0..12 {
            if remain <= 0.000001 {
                break;
            }
            let mut hit = remain;
            let mut normal = Point::default();
            let mut surface = Point::default();
            let mut contact = false;
            let mut goal = None;
            let mut plane = |time: f32, n: Point, score: Option<usize>| {
                if time >= 0.0 && time <= hit {
                    hit = time;
                    normal = n;
                    surface = Point::default();
                    contact = score.is_none();
                    goal = score;
                }
            };
            if self.velocity.x < 0.0 {
                plane(
                    (l + pr - self.puck.x) / self.velocity.x,
                    Point::new(1.0, 0.0),
                    None,
                );
            }
            if self.velocity.x > 0.0 {
                plane(
                    (r - pr - self.puck.x) / self.velocity.x,
                    Point::new(-1.0, 0.0),
                    None,
                );
            }
            for (edge, ny, scorer) in [(t, 1.0, 0), (b, -1.0, 1)] {
                if self.velocity.y * ny >= 0.0 {
                    continue;
                }
                let time = (edge + ny * pr - self.puck.y) / self.velocity.y;
                let x = self.puck.x + self.velocity.x * time;
                if x <= gl || x >= gr {
                    plane(time, Point::new(0.0, ny), None);
                }
                let crossing = (edge - ny * pr - self.puck.y) / self.velocity.y;
                let cross_x = self.puck.x + self.velocity.x * crossing;
                if cross_x > gl + self.post_radius() + pr && cross_x < gr - self.post_radius() - pr
                {
                    plane(crossing, Point::default(), Some(scorer));
                }
            }
            for (i, &v) in pv.iter().enumerate() {
                if !self.live && i != if self.played.is_multiple_of(2) { 0 } else { 1 } {
                    continue;
                }
                if let Some((time, n)) = sweep_paddle(
                    sub(self.puck, self.paddles[i]),
                    sub(self.velocity, v),
                    26.0 * self.scale(),
                    pr + 6.0 * self.scale(),
                    hit,
                ) {
                    hit = time;
                    normal = n;
                    surface = v;
                    contact = true;
                    goal = None;
                }
            }
            for center in [
                Point::new(gl, t),
                Point::new(gr, t),
                Point::new(gl, b),
                Point::new(gr, b),
            ] {
                let delta = sub(self.puck, center);
                if let Some(time) = sweep(delta, self.velocity, pr + self.post_radius(), hit) {
                    let n = add(delta, mul(self.velocity, time));
                    hit = time;
                    normal = mul(n, 1.0 / length(n).max(0.001));
                    surface = Point::default();
                    contact = true;
                    goal = None;
                }
            }
            self.puck = add(self.puck, mul(self.velocity, hit));
            for (p, v) in self.paddles.iter_mut().zip(pv) {
                *p = add(*p, mul(v, hit));
            }
            remain -= hit;
            if goal.is_some() {
                return goal;
            }
            if !contact {
                break;
            }
            let relative = sub(self.velocity, surface);
            let approach = dot(relative, normal);
            if approach < 0.0 {
                self.velocity = sub(self.velocity, mul(normal, 1.92 * approach));
                if length(surface) > 0.0 {
                    self.live = true;
                }
            }
            self.puck = add(self.puck, mul(normal, 0.02));
            let speed = length(self.velocity);
            let cap = 1400.0 * self.scale();
            if speed > cap {
                self.velocity = mul(self.velocity, cap / speed);
            }
        }
        None
    }
    pub fn update(&mut self, dt: f32) {
        if self.played >= 10 {
            return;
        }
        self.accumulator += dt.clamp(0.0, 0.05);
        while self.accumulator >= STEP {
            self.accumulator -= STEP;
            self.wait += STEP;
            self.ai();
            let pv = [
                self.paddle_velocity(0, self.target),
                self.paddle_velocity(1, self.ai_target),
            ];
            if let Some(scorer) = self.physics(pv) {
                self.scores[scorer] += 1;
                self.played += 1;
                if self.played < 10 {
                    self.serve();
                } else {
                    self.velocity = Point::default();
                    self.dragging = false;
                    self.live = false;
                }
                break;
            }
            self.velocity = mul(self.velocity, 1.0 - 0.012 * STEP);
            if self.live {
                if length(self.velocity) < 18.0 * self.scale() {
                    self.stalled += STEP;
                } else {
                    self.stalled = 0.0;
                }
                if self.stalled > 3.0 {
                    self.serve();
                    break;
                }
            }
        }
    }
    pub fn restart(&mut self) {
        let difficulty = self.pending;
        *self = Self::new(self.height, self.width);
        self.pending = difficulty;
        self.serve();
    }
    pub fn resize(&mut self, w: f32, h: f32) {
        if self.dimensions() != (w, h) {
            self.width = h;
            self.height = w;
            self.restart();
        }
    }
    pub fn dimensions(&self) -> (f32, f32) {
        (self.height, self.width)
    }
    fn screen_to_field(&self, p: Point) -> Point {
        Point::new(p.y, self.height - p.x)
    }
    fn to_screen(&self, p: Point) -> Point {
        Point::new(self.height - p.y, p.x)
    }
    fn orient(&self, items: &mut [Primitive]) {
        for item in items {
            match item {
                Primitive::Circle { center, .. } => *center = self.to_screen(*center),
                Primitive::Line { from, to, .. } => {
                    *from = self.to_screen(*from);
                    *to = self.to_screen(*to);
                }
                Primitive::Image { at, size, .. } => {
                    let center =
                        self.to_screen(Point::new(at.x + size.x * 0.5, at.y + size.y * 0.5));
                    *at = Point::new(center.x - size.x * 0.5, center.y - size.y * 0.5);
                }
                _ => {}
            }
        }
    }
    pub fn scenery(&self, icons: &[Arc<Icon>], language: Language) -> Vec<Primitive> {
        let (_, _, t, b) = self.area();
        let (gl, gr) = self.goal();
        let mut out = vec![];
        let radius = self.post_radius();
        for (side, y) in [t, b].into_iter().enumerate() {
            for x in [gl, gr] {
                if let Some(image) = icons.get((side + 1) % icons.len().max(1)) {
                    out.push(Primitive::Image {
                        at: Point::new(x - radius, y - radius),
                        size: Point::new(radius * 2.0, radius * 2.0),
                        image: image.clone(),
                    });
                } else {
                    out.push(Primitive::Circle {
                        center: Point::new(x, y),
                        radius,
                        color: 0xffd4d9df,
                        width: 0.0,
                    });
                }
            }
        }
        self.orient(&mut out);
        out.extend(self.hud(language));
        out
    }
    pub fn scene_key(&self) -> SceneKey {
        SceneKey {
            scores: self.scores,
            played: self.played,
            live: self.live,
        }
    }
    pub fn sprite_positions(&self) -> [Point; 3] {
        [
            self.to_screen(self.paddles[0]),
            self.to_screen(self.paddles[1]),
            self.to_screen(self.puck),
        ]
    }
    pub fn sprite_shapes(&self, icons: &[Arc<Icon>]) -> [Vec<Primitive>; 3] {
        let s = self.scale();
        let pr = self.radii().0;
        let paddle = |side: usize, color| {
            let mut shape = vec![Primitive::Line {
                from: Point::new(0.0, -26.0 * s),
                to: Point::new(0.0, 26.0 * s),
                color: if icons.is_empty() { color } else { 0x01000000 },
                width: 12.0 * s,
            }];
            if let Some(image) = icons.get((side + 1) % icons.len().max(1)) {
                for i in 0..5 {
                    shape.push(Primitive::Image {
                        at: Point::new(-6.0 * s, (-32.0 + i as f32 * 13.0) * s),
                        size: Point::new(12.0 * s, 12.0 * s),
                        image: image.clone(),
                    });
                }
                shape.push(Primitive::Line {
                    from: Point::new(0.0, -26.0 * s),
                    to: Point::new(0.0, 26.0 * s),
                    color,
                    width: s,
                });
            }
            shape
        };
        let mut puck = vec![Primitive::Circle {
            center: Point::default(),
            radius: pr,
            color: if icons.is_empty() {
                0xffe4e6e9
            } else {
                0x01000000
            },
            width: 0.0,
        }];
        if let Some(image) = icons.first() {
            puck.push(Primitive::Image {
                at: Point::new(-pr, -pr),
                size: Point::new(pr * 2.0, pr * 2.0),
                image: image.clone(),
            });
        }
        [paddle(0, 0xff73a9e8), paddle(1, 0xffe78e82), puck]
    }
    #[cfg(test)]
    pub fn objects(&self, icons: &[Arc<Icon>], _language: Language) -> Vec<Primitive> {
        let mut objects = Vec::new();
        for (mut shape, p) in self
            .sprite_shapes(icons)
            .into_iter()
            .zip(self.sprite_positions())
        {
            for item in &mut shape {
                match item {
                    Primitive::Line { from, to, .. } => {
                        *from = add(*from, p);
                        *to = add(*to, p);
                    }
                    Primitive::Circle { center, .. } => *center = add(*center, p),
                    Primitive::Image { at, .. } => *at = add(*at, p),
                    _ => {}
                }
            }
            objects.extend(shape);
        }
        objects
    }
    fn hud(&self, language: Language) -> Vec<Primitive> {
        let mut out = Vec::with_capacity(2);
        let status = if self.played >= 10 {
            if self.scores[0] > self.scores[1] {
                language.text(Text::YouWin)
            } else if self.scores[0] < self.scores[1] {
                language.text(Text::ComputerWins)
            } else {
                language.text(Text::Draw)
            }
        } else if !self.live {
            if self.played.is_multiple_of(2) {
                language.text(Text::YourServe)
            } else {
                language.text(Text::ComputerServe)
            }
        } else {
            ""
        };
        out.push(Primitive::Text {
            at: Point::new(64.0, 14.0),
            text: format!(
                "{}  {}{}",
                language.format(
                    Text::HockeyScore,
                    &[&self.scores[0], &self.scores[1], &(self.played + 1).min(10)]
                ),
                status,
                if self.played >= 10 {
                    format!(" · {}", language.text(Text::PlayAgain))
                } else {
                    String::new()
                }
            ),
            size: 16.0,
        });
        out.push(Primitive::Text {
            at: Point::new(64.0, 40.0),
            text: format!(
                "{} · {}",
                language.text(Text::HockeyControls),
                language.text(Text::Escape)
            ),
            size: 14.0,
        });
        out
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn icon_posts_and_paddles_match_geometry_and_clear_goals_score() {
        let mut g = Game::new(1280.0, 720.0);
        let icons = vec![Arc::new(Icon {
            width: 1,
            height: 1,
            pixels: vec![0xffffffff],
        })];
        let images: Vec<_> = g
            .scenery(&icons, Language::English)
            .into_iter()
            .filter_map(|p| {
                if let Primitive::Image { at, size, .. } = p {
                    assert_eq!(
                        size,
                        Point::new(g.post_radius() * 2.0, g.post_radius() * 2.0)
                    );
                    Some(g.screen_to_field(Point::new(at.x + size.x / 2.0, at.y + size.y / 2.0)))
                } else {
                    None
                }
            })
            .collect();
        let (gl, gr) = g.goal();
        let (_, _, t, b) = g.area();
        assert_eq!(images.len(), 4);
        for (actual, expected) in images.iter().zip([
            Point::new(gl, t),
            Point::new(gr, t),
            Point::new(gl, b),
            Point::new(gr, b),
        ]) {
            assert!(actual.distance(expected) < 0.001);
        }
        for shape in g.sprite_shapes(&icons).iter().take(2) {
            let mut count = 0;
            for p in shape {
                if let Primitive::Image { at, size, .. } = p {
                    count += 1;
                    assert!(at.x >= -6.0 * g.scale() && at.x + size.x <= 6.0 * g.scale() + 0.001);
                    assert!(at.y >= -32.0 * g.scale() && at.y + size.y <= 32.0 * g.scale() + 0.001);
                }
            }
            assert_eq!(count, 5);
        }
        assert!(g.sprite_shapes(&[]).iter().all(|s| !s.is_empty()));
        for x in [
            gl + g.post_radius() + g.radii().0 + 1.0,
            gr - g.post_radius() - g.radii().0 - 1.0,
        ] {
            g.puck = Point::new(x, t + 30.0);
            g.velocity = Point::new(0.0, -10000.0);
            g.live = true;
            assert_eq!(g.physics([Point::default(); 2]), Some(0));
        }
    }
    #[test]
    fn ai_serves_and_fast_puck_hits_paddle_and_post() {
        let mut g = Game::new(1280.0, 720.0);
        g.played = 1;
        g.serve();
        for _ in 0..240 {
            g.update(1.0 / 120.0);
        }
        assert!(g.live);
        assert!(length(g.velocity) > 0.0);
        g.serve();
        g.live = true;
        g.puck = Point::new(g.paddles[1].x, g.paddles[1].y + 50.0);
        g.velocity = Point::new(0.0, -10000.0);
        assert_eq!(g.physics([Point::default(); 2]), None);
        assert!(g.velocity.y > 0.0);
        let (gl, _) = g.goal();
        let (_, _, top, _) = g.area();
        g.puck = Point::new(gl, top + 30.0);
        g.velocity = Point::new(0.0, -10000.0);
        assert_eq!(g.physics([Point::default(); 2]), None);
        assert!(g.velocity.y > 0.0);
        assert_eq!(g.played, 1);
    }
    #[test]
    fn horizontal_layout_pointer_mapping_and_resize() {
        let mut g = Game::new(1600.0, 900.0);
        assert_eq!(g.dimensions(), (1600.0, 900.0));
        let player = g.to_screen(g.paddles[0]);
        let opponent = g.to_screen(g.paddles[1]);
        assert!(player.x < 800.0 && opponent.x > 800.0);
        assert!((player.y - opponent.y).abs() < 0.01);
        assert!(g.begin(player));
        g.aim(Point::new(650.0, 450.0));
        let before = g.to_screen(g.paddles[0]);
        g.update(STEP);
        assert!(g.to_screen(g.paddles[0]).x > before.x);
        g.resize(1920.0, 1080.0);
        assert_eq!(g.dimensions(), (1920.0, 1080.0));
        assert_eq!(
            g.scenery(&[], Language::English)
                .iter()
                .filter(|p| !matches!(p, Primitive::Text { .. }))
                .count(),
            4
        ); // only two goals, no pitch lines
    }
    #[test]
    fn paddle_has_a_flat_face_and_rounded_ends() {
        let (_, normal) = sweep_paddle(
            Point::new(10.0, 40.0),
            Point::new(0.0, -1000.0),
            26.0,
            18.0,
            0.1,
        )
        .unwrap();
        assert_eq!(normal, Point::new(0.0, 1.0));
        let (_, corner) = sweep_paddle(
            Point::new(35.0, 40.0),
            Point::new(0.0, -1000.0),
            26.0,
            18.0,
            0.1,
        )
        .unwrap();
        assert!(corner.x > 0.0 && corner.y > 0.0);
        assert!(
            sweep_paddle(
                Point::new(46.0, 40.0),
                Point::new(0.0, -1000.0),
                26.0,
                18.0,
                0.1
            )
            .is_none()
        );
    }
    #[test]
    fn ai_mistakes_are_short_and_have_a_cooldown() {
        let mut found = false;
        for seed in 1..200 {
            let mut g = Game::new(1280.0, 720.0);
            g.rng = Random::new(seed);
            g.live = true;
            g.velocity = Point::new(0.0, -300.0);
            g.ai();
            if g.mistake_time > 0.0 {
                assert!((0.25..=0.4).contains(&g.mistake_time));
                assert_eq!(g.ai_target, g.paddles[1]);
                g.mistake_time = 0.0;
                g.defending = false;
                g.rng = Random::new(seed);
                g.ai();
                assert_eq!(g.mistake_time, 0.0);
                assert!(g.mistake_cooldown > 2.9);
                found = true;
                break;
            }
        }
        assert!(found);
    }
    #[test]
    fn swept_contacts() {
        let t = sweep(
            Point::new(-100.0, 0.0),
            Point::new(10000.0, 0.0),
            20.0,
            0.02,
        )
        .unwrap();
        assert!((t - 0.008).abs() < 0.00001);
        assert!(
            sweep(
                Point::new(-100.0, 30.0),
                Point::new(10000.0, 0.0),
                20.0,
                0.02
            )
            .is_none()
        );
    }
    #[test]
    fn ten_goals_alternate_and_draw() {
        let mut g = Game::new(1280.0, 720.0);
        for n in 0..10 {
            assert_eq!(g.played, n);
            let (_, _, t, b) = g.area();
            g.live = true;
            g.puck = Point::new(g.width * 0.5, if n % 2 == 0 { t + 2.0 } else { b - 2.0 });
            g.velocity = Point::new(0.0, if n % 2 == 0 { -1200.0 } else { 1200.0 });
            g.update(0.05);
        }
        assert_eq!(g.scores, [5, 5]);
        assert!(!g.needs_tick());
    }
    #[test]
    fn rollback_difficulty_and_stall() {
        let mut g = Game::new(1280.0, 720.0);
        g.live = true;
        g.configure(Difficulty::Hard);
        assert_eq!(g.difficulty, Difficulty::Normal);
        g.hide();
        assert_eq!(g.difficulty, Difficulty::Hard);
        assert_eq!(g.played, 0);
        g.live = true;
        g.puck = Point::new(g.width * 0.5, g.height * 0.75);
        for _ in 0..65 {
            g.update(0.05);
        }
        assert!(!g.live);
        assert_eq!(g.played, 0);
    }
    #[test]
    fn drag_updates_targets_without_requesting_extra_draws() {
        let mut g = Game::new(1280.0, 720.0);
        let start = g.sprite_positions()[0];
        assert!(g.begin(start));
        for i in 0..100 {
            assert!(!g.aim(Point::new(start.x + 30.0 + i as f32, start.y)));
        }
        assert_eq!(g.sprite_positions()[0], start);
        g.update(1.0 / 60.0);
        assert!(g.sprite_positions()[0].x > start.x);
    }
    #[test]
    fn seeded_ai_and_speed_limit() {
        let mut a = Game::new(1280.0, 720.0);
        let mut b = Game::new(1280.0, 720.0);
        a.rng = Random::new(42);
        b.rng = Random::new(42);
        a.live = true;
        b.live = true;
        for _ in 0..60 {
            let old = a.paddles[1];
            a.update(STEP);
            b.update(STEP);
            assert_eq!(a.paddles, b.paddles);
            assert!(old.distance(a.paddles[1]) <= 320.0 * a.scale() * STEP + 0.01);
        }
    }
}
