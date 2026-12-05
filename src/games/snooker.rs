mod spin;
use super::table_physics::*;
use crate::shared::language::{Language, Text};
use crate::shared::{GameKey, Icon, Point, Primitive};
use spin::Spin;
use std::sync::Arc;
const MAX_SPEED: f32 = 1050.0;
const FRICTION: f32 = 95.0;
const COLORS: [u32; 8] = [
    0xfff4f4f5, 0xffdf424c, 0xffeccb48, 0xff51a876, 0xff966440, 0xff498bda, 0xffe78bba, 0xff17171d,
];
#[derive(Clone, Copy, Debug, PartialEq)]
enum Target {
    Red,
    Color,
    Clearing(u8),
    Done,
}
#[derive(Clone)]
struct Snapshot {
    balls: Vec<Ball>,
    score: i32,
    target: Target,
}
pub struct Game {
    pub balls: Vec<Ball>,
    pub score: i32,
    pub area: Bounds,
    pub radius: f32,
    pub aim_line: bool,
    pub foul_penalty: bool,
    dimensions: (f32, f32),
    spots: Vec<Point>,
    target: Target,
    aim_point: Point,
    aim_dirty: bool,
    power: f32,
    tip: f32,
    held: [bool; 6],
    held_time: f32,
    spin: Spin,
    hud_dirty: bool,
    accumulator: f32,
    snapshot: Option<Snapshot>,
    first: Option<u8>,
    potted: Vec<usize>,
}
impl Game {
    pub fn new(w: f32, h: f32) -> Self {
        let (width, height) = (w, h);
        let area = Bounds {
            left: 0.0,
            top: 0.0,
            right: w,
            bottom: h,
        };
        let r = (width / 64.0).clamp(4.0, 20.0);
        let pos = |x: f32, y: f32| Point::new(area.left + width * x, area.top + height * y);
        let mut spots = vec![pos(0.18, 0.64)];
        for row in 0..5 {
            for col in 0..=row {
                spots.push(Point::new(
                    area.left + width * 0.72 + row as f32 * r * 1.76,
                    area.top + height * 0.5 + (col as f32 - row as f32 * 0.5) * r * 2.04,
                ));
            }
        }
        spots.extend([
            pos(0.2, 0.73),
            pos(0.2, 0.27),
            pos(0.2, 0.5),
            pos(0.5, 0.5),
            pos(0.72, 0.5),
        ]);
        spots[20].x -= r * 2.1;
        spots.push(pos(0.92, 0.5));
        let balls = spots.iter().map(|&p| Ball::new(p)).collect();
        let aim_point = spots[1];
        Self {
            balls,
            spots,
            score: 0,
            area,
            radius: r,
            aim_line: true,
            foul_penalty: false,
            dimensions: (w, h),
            target: Target::Red,
            aim_point,
            aim_dirty: false,
            power: 0.5,
            tip: 0.0,
            held: [false; 6],
            held_time: 0.0,
            spin: Spin::default(),
            hud_dirty: true,
            accumulator: 0.0,
            snapshot: None,
            first: None,
            potted: vec![],
        }
    }
    fn value(index: usize) -> u8 {
        if index == 0 {
            0
        } else if index <= 15 {
            1
        } else {
            (index - 14) as u8
        }
    }
    fn wanted(&self) -> u8 {
        match self.target {
            Target::Red => 1,
            Target::Color => 0,
            Target::Clearing(v) => v,
            Target::Done => 0,
        }
    }
    pub fn moving(&self) -> bool {
        self.snapshot.is_some()
    }
    pub fn dimensions(&self) -> (f32, f32) {
        self.dimensions
    }
    pub fn resize(&mut self, w: f32, h: f32) {
        if self.dimensions != (w, h) {
            let score = self.score;
            *self = Self::new(w, h);
            self.score = score;
        }
    }
    pub fn restart(&mut self) {
        *self = Self::new(self.dimensions.0, self.dimensions.1);
    }
    pub fn take_scene_dirty(&mut self) -> bool {
        std::mem::take(&mut self.hud_dirty)
    }
    pub fn hide(&mut self) {
        self.hud_dirty = true;
        self.cancel();
        self.clear_keys();
        if let Some(s) = self.snapshot.take() {
            self.balls = s.balls;
            self.score = s.score;
            self.target = s.target;
        }
        self.first = None;
        self.potted.clear();
        self.spin = Spin::default();
        self.accumulator = 0.0;
    }
    pub fn cancel(&mut self) -> bool {
        let changed = self.held.iter().any(|&v| v);
        self.clear_keys();
        changed
    }
    fn clear_keys(&mut self) {
        self.held = [false; 6];
        self.held_time = 0.0;
        self.aim_dirty = false;
    }
    pub fn focus(&mut self, focused: bool) {
        if !focused {
            self.cancel();
            self.clear_keys();
        }
    }
    pub fn needs_tick(&self) -> bool {
        self.moving()
            || (self.target != Target::Done
                && (self.aim_dirty || self.held[..4].iter().any(|&v| v)))
    }
    fn adjust_keys(&mut self, move_step: f32, tip_step: f32) {
        let dx = i32::from(self.held[1]) - i32::from(self.held[0]);
        let dy = i32::from(self.held[3]) - i32::from(self.held[2]);
        self.aim_point.x =
            (self.aim_point.x + dx as f32 * move_step).clamp(self.area.left, self.area.right);
        if self.held[5] {
            let tip = (self.tip - dy as f32 * tip_step).clamp(-1.0, 1.0);
            self.hud_dirty |= tip != self.tip;
            self.tip = tip;
        } else {
            self.aim_point.y =
                (self.aim_point.y + dy as f32 * move_step).clamp(self.area.top, self.area.bottom);
        }
    }
    pub fn key(&mut self, key: GameKey, down: bool) {
        let index = key as usize;
        if !down {
            if key == GameKey::Shift {
                self.held[2] = false;
                self.held[3] = false;
                self.held_time = 0.0;
            }
            self.held[index] = false;
            if index < 4 {
                self.held_time = 0.0;
            }
            return;
        }
        if self.held[index] {
            return;
        }
        self.held[index] = true;
        if key == GameKey::Space {
            if self.moving() {
                self.hide();
                self.held[4] = true;
            } else {
                self.shoot();
            }
            return;
        }
        if self.moving() || self.target == Target::Done {
            return;
        }
        if index < 4 {
            self.held_time = 0.0;
            self.adjust_keys(0.25, 0.025);
        }
    }
    pub fn movable_icons(&self) -> Vec<crate::shared::placement::MovableIcon> {
        if self.moving() {
            return vec![];
        }
        self.balls
            .iter()
            .enumerate()
            .filter(|(_, b)| b.live)
            .map(|(id, b)| crate::shared::placement::MovableIcon {
                id,
                center: b.p,
                radius: self.radius,
            })
            .collect()
    }
    pub fn place_icon(&mut self, id: usize, point: Point) -> bool {
        if self.moving() || self.balls.get(id).is_none_or(|b| !b.live) {
            return false;
        }
        let r = self.radius;
        let p = Point::new(
            point.x.clamp(self.area.left + r, self.area.right - r),
            point.y.clamp(self.area.top + r, self.area.bottom - r),
        );
        if !self.vacant(p, id)
            || self
                .pockets()
                .iter()
                .any(|&hole| p.distance(hole) <= 2.0 * r)
        {
            return false;
        }
        self.restore_icon(id, p);
        true
    }
    pub fn restore_icon(&mut self, id: usize, p: Point) {
        if !self.moving()
            && let Some(ball) = self.balls.get_mut(id)
        {
            ball.p = p;
            ball.v = Point::default();
        }
    }
    pub fn begin(&mut self, _: Point) -> bool {
        false
    }
    pub fn aim(&mut self, p: Point) -> bool {
        if self.moving() || self.target == Target::Done {
            return false;
        }
        let point = Point::new(
            p.x.clamp(self.area.left, self.area.right),
            p.y.clamp(self.area.top, self.area.bottom),
        );
        self.aim_dirty |= point != self.aim_point;
        self.aim_point = point;
        false
    }
    pub fn wheel(&mut self, delta: i32) -> bool {
        if self.moving() || self.target == Target::Done {
            return false;
        }
        let power = (self.power + delta as f32 / 120.0 * 0.05).clamp(0.0, 1.0);
        self.hud_dirty |= power != self.power;
        self.aim_dirty |= power != self.power;
        self.power = power;
        false
    }
    fn velocity(&self) -> Point {
        let p = self.balls[0].p;
        let dx = self.aim_point.x - p.x;
        let dy = self.aim_point.y - p.y;
        let distance = dx.hypot(dy);
        if distance < 0.01 {
            Point::default()
        } else {
            let speed = self.power * MAX_SPEED;
            Point::new(dx / distance * speed, dy / distance * speed)
        }
    }
    pub fn release(&mut self) {}
    fn shoot(&mut self) {
        if self.moving()
            || self.target == Target::Done
            || self.power <= 0.0
            || speed(self.velocity()) < 0.01
        {
            return;
        }
        self.aim_dirty = false;
        self.snapshot = Some(Snapshot {
            balls: self.balls.clone(),
            score: self.score,
            target: self.target,
        });
        self.first = None;
        self.potted.clear();
        self.hud_dirty = true;
        self.accumulator = 0.0;
        self.balls[0].v = self.velocity();
        self.spin = Spin::launch(self.balls[0].v, self.tip);
        self.held[..4].fill(false);
        self.held_time = 0.0;
    }
    fn pockets(&self) -> [Point; 6] {
        let a = self.area;
        let mid = (a.left + a.right) * 0.5;
        let inset = self.radius * 1.1;
        [
            Point::new(a.left, a.top),
            Point::new(mid, a.top - inset),
            Point::new(a.right, a.top),
            Point::new(a.left, a.bottom),
            Point::new(mid, a.bottom + inset),
            Point::new(a.right, a.bottom),
        ]
    }
    pub fn update(&mut self, elapsed: f32) {
        if !self.moving() {
            self.aim_dirty = false;
            if self.target != Target::Done && (self.aim_dirty || self.held[..4].iter().any(|&v| v))
            {
                let dt = elapsed.clamp(0.0, 0.05);
                self.held_time += dt;
                if self.held_time > 0.2 {
                    self.adjust_keys(
                        dt * (15.0 + (self.held_time - 0.2) * 160.0).min(240.0),
                        dt * 0.7,
                    );
                }
            }
            return;
        }
        if elapsed > 0.25 {
            self.accumulator = 0.0;
            return;
        }
        self.accumulator += elapsed.max(0.0);
        while self.accumulator >= STEP {
            self.accumulator -= STEP;
            let pockets = self.pockets();
            let fastest = self
                .balls
                .iter()
                .filter(|b| b.live)
                .map(|b| speed(b.v))
                .fold(0.0, f32::max);
            let count = (fastest * STEP / (self.radius * 0.5)).ceil().max(1.0) as usize;
            let dt = STEP / count as f32;
            for _ in 0..count {
                for (i, b) in self.balls.iter_mut().enumerate() {
                    if !b.live {
                        continue;
                    }
                    if i == 0 {
                        self.spin.travel(b, dt);
                    } else {
                        travel(b, FRICTION, dt);
                    }
                    match Self::boundary(b, self.area, self.radius, &pockets) {
                        Boundary::Pocket => {
                            b.live = false;
                            b.v = Point::default();
                            self.potted.push(i);
                        }
                        Boundary::Wall if i == 0 => self.spin.cushion(b.v),
                        _ => {}
                    }
                }
                // A second contact pass propagates impulses through a tightly packed rack.
                for _ in 0..2 {
                    for (a, b) in collide(&mut self.balls, self.radius, 0.96) {
                        if a == 0 && self.first.is_none() {
                            self.first = Some(Self::value(b));
                        }
                    }
                }
            }
            if !moving(&self.balls) && (!self.balls[0].live || !self.spin.moving()) {
                self.settle();
                break;
            }
        }
    }
    fn vacant(&self, p: Point, index: usize) -> bool {
        self.balls
            .iter()
            .enumerate()
            .all(|(i, b)| i == index || !b.live || p.distance(b.p) > self.radius * 2.01)
    }
    fn respot(&mut self, index: usize) {
        let mut candidates = vec![self.spots[index]];
        if index > 0 {
            candidates.extend((16..22).rev().map(|i| self.spots[i]));
        }
        // Search the original spot's vertical line first, then a bounded table grid.
        let step = self.radius * 2.05;
        for n in 1..=(self.area.height() / step) as usize {
            for sign in [-1.0, 1.0] {
                let p = Point::new(
                    self.spots[index].x,
                    self.spots[index].y + sign * n as f32 * step,
                );
                if p.y >= self.area.top + self.radius && p.y <= self.area.bottom - self.radius {
                    candidates.push(p);
                }
            }
        }
        let right = if index == 0 {
            self.area.left + self.area.width() * 0.2
        } else {
            self.area.right - self.radius
        };
        let mut y = self.area.top + self.radius;
        while y <= self.area.bottom - self.radius {
            let mut x = self.area.left + self.radius;
            while x <= right {
                candidates.push(Point::new(x, y));
                x += step;
            }
            y += step;
        }
        if let Some(p) = candidates.into_iter().find(|&p| self.vacant(p, index)) {
            self.balls[index] = Ball::new(p);
        }
    }
    fn settle(&mut self) {
        self.hud_dirty = true;
        let wanted = self.wanted();
        let accepts = |v: u8| {
            if self.target == Target::Color {
                (2..=7).contains(&v)
            } else {
                v == wanted
            }
        };
        let mut foul = self.first.is_none_or(|v| !accepts(v));
        let mut penalty = 4.max(wanted).max(self.first.unwrap_or(0));
        let mut points = 0;
        for &i in &self.potted {
            let v = Self::value(i);
            penalty = penalty.max(v);
            if !accepts(v) {
                foul = true;
            } else {
                points += v as i32;
            }
        }
        if self.target == Target::Color
            && self.potted.iter().filter(|&&i| Self::value(i) >= 2).count() > 1
        {
            foul = true;
        }
        if foul {
            if self.foul_penalty {
                self.score -= penalty as i32;
            }
        } else {
            self.score += points;
        }
        let potted = self.potted.clone();
        for i in potted {
            if i == 0 || (i >= 16 && (foul || !matches!(self.target, Target::Clearing(_)))) {
                self.respot(i);
            }
        }
        let reds = self.balls[1..16].iter().any(|b| b.live);
        self.target = if foul || points == 0 {
            if reds {
                Target::Red
            } else {
                match self.target {
                    Target::Clearing(v) => Target::Clearing(v),
                    _ => Target::Clearing(2),
                }
            }
        } else {
            match self.target {
                Target::Red => Target::Color,
                Target::Color => {
                    if reds {
                        Target::Red
                    } else {
                        Target::Clearing(2)
                    }
                }
                Target::Clearing(7) => Target::Done,
                Target::Clearing(v) => Target::Clearing(v + 1),
                Target::Done => Target::Done,
            }
        };
        self.snapshot = None;
        self.spin = Spin::default();
        self.held = [false; 6];
    }
    pub fn scenery(&self, language: Language) -> Vec<Primitive> {
        let mut out = Vec::new();
        for p in self.pockets() {
            out.push(Primitive::Circle {
                center: p,
                radius: self.radius * 2.0,
                color: 0xff17171c,
                width: 0.0,
            });
        }
        out.push(label(Point::new(64.0, 12.0), self.score.to_string()));
        if self.target != Target::Done {
            let center = Point::new(128.0, 22.0);
            match self.target {
                Target::Color => {
                    for (radius, color) in [(7.0, COLORS[5]), (5.0, COLORS[6]), (3.0, COLORS[2])] {
                        out.push(Primitive::Circle {
                            center,
                            radius,
                            color,
                            width: 0.0,
                        });
                    }
                }
                target => out.push(Primitive::Circle {
                    center,
                    radius: 7.0,
                    color: COLORS[if target == Target::Red {
                        1
                    } else {
                        self.wanted() as usize
                    }],
                    width: 0.0,
                }),
            }
            out.push(label(
                Point::new(143.0, 12.0),
                language
                    .text(if self.target == Target::Red {
                        Text::Red
                    } else {
                        Text::AnyColour
                    })
                    .into(),
            ));
        }
        let demo = Point::new(self.area.right - 48.0, self.area.top + 52.0);
        out.push(Primitive::Circle {
            center: demo,
            radius: 20.0,
            color: 0xffe9edf2,
            width: 0.0,
        });
        out.push(Primitive::Circle {
            center: Point::new(demo.x, demo.y - self.tip * 10.0),
            radius: 3.0,
            color: 0xffcf744a,
            width: 0.0,
        });
        let start = Point::new(demo.x - 25.0, demo.y + 32.0);
        out.push(Primitive::Line {
            from: start,
            to: Point::new(start.x + 50.0, start.y),
            color: 0xff555962,
            width: 4.0,
        });
        if self.power > 0.0 {
            out.push(Primitive::Line {
                from: start,
                to: Point::new(start.x + 50.0 * self.power, start.y),
                color: 0xfff1ce83,
                width: 4.0,
            });
        }
        out
    }
    pub fn objects(&self, icons: &[Arc<Icon>], _language: Language) -> Vec<Primitive> {
        let mut out = Vec::new();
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
                    COLORS[Self::value(i) as usize],
                );
            }
        }
        if !self.moving() && self.target != Target::Done {
            let p = self.preview(&mut out, self.aim_line);
            out.push(Primitive::Circle {
                center: p,
                radius: 3.0,
                color: 0xfff1ce83,
                width: 1.0,
            });
            for (from, to) in [
                (Point::new(p.x - 8.0, p.y), Point::new(p.x - 4.0, p.y)),
                (Point::new(p.x + 4.0, p.y), Point::new(p.x + 8.0, p.y)),
                (Point::new(p.x, p.y - 8.0), Point::new(p.x, p.y - 4.0)),
                (Point::new(p.x, p.y + 4.0), Point::new(p.x, p.y + 8.0)),
            ] {
                out.push(Primitive::Line {
                    from,
                    to,
                    color: 0xfff1ce83,
                    width: 1.0,
                });
            }
        }
        out
    }
}

#[derive(PartialEq)]
enum Boundary {
    Clear,
    Wall,
    Pocket,
}
struct Leg {
    end: Ball,
    other: Option<(usize, Ball)>,
    contact: bool,
    spin: Spin,
    path: Vec<Point>,
}
impl Game {
    /// The mouth is the visible intersection of this same circle with the work area.
    /// Let a centre enter that circle before applying the cushion, including edge pockets.
    fn boundary(b: &mut Ball, area: Bounds, r: f32, pockets: &[Point; 6]) -> Boundary {
        if pockets.iter().any(|p| b.p.distance(*p) <= r * 2.0) {
            return Boundary::Pocket;
        }
        // The middle pockets extend outside the area: do not bounce a ball in their mouth.
        let mouth = pockets.iter().any(|p| {
            let edge_y = if p.y < area.top {
                area.top
            } else if p.y > area.bottom {
                area.bottom
            } else {
                return false;
            };
            let half = (4.0 * r * r - (p.y - edge_y).powi(2)).sqrt();
            (b.p.x - p.x).abs() < half && (b.p.y - edge_y).abs() < r * 1.5
        });
        if mouth {
            return Boundary::Clear;
        }
        let before = b.v;
        cushion(b, area, r);
        if before != b.v {
            Boundary::Wall
        } else {
            Boundary::Clear
        }
    }
    fn predict_leg(
        &self,
        mut body: Ball,
        index: usize,
        limit: f32,
        skip: Option<usize>,
        mut spin: Spin,
    ) -> Leg {
        let mut distance = 0.0;
        let mut path = vec![body.p];
        let mut contact = false;
        let mut other_hit = None;
        let pockets = self.pockets();
        for _ in 0..6000 {
            if (speed(body.v) < 0.01 && (index != 0 || !spin.moving())) || distance >= limit {
                break;
            }
            let old = body.p;
            let dt = STEP / (speed(body.v) * STEP / (self.radius * 0.5)).ceil().max(1.0);
            if index == 0 {
                spin.travel(&mut body, dt);
            } else {
                travel(&mut body, FRICTION, dt);
            }
            let step = old.distance(body.p);
            if distance + step > limit && step > 0.0 {
                let f = (limit - distance) / step;
                body.p = Point::new(
                    old.x + (body.p.x - old.x) * f,
                    old.y + (body.p.y - old.y) * f,
                );
            }
            distance += step;
            if path.last().unwrap().distance(body.p) >= 10.0 {
                path.push(body.p);
            }
            match Self::boundary(&mut body, self.area, self.radius, &pockets) {
                Boundary::Pocket => break,
                Boundary::Wall => {
                    if index == 0 {
                        spin.cushion(body.v);
                    }
                    contact = true;
                    break;
                }
                Boundary::Clear => {}
            }
            for (i, other) in self.balls.iter().enumerate() {
                if i == index || Some(i) == skip || !other.live {
                    continue;
                }
                let mut pair = [body.clone(), other.clone()];
                if !collide(&mut pair, self.radius, 0.96).is_empty() {
                    body = pair[0].clone();
                    other_hit = Some((i, pair[1].clone()));
                    contact = true;
                    break;
                }
            }
            if contact {
                break;
            }
        }
        if path.last().unwrap().distance(body.p) > 0.1 {
            path.push(body.p);
        }
        Leg {
            end: body,
            other: other_hit,
            contact,
            spin,
            path,
        }
    }
    fn preview(&self, out: &mut Vec<Primitive>, show_line: bool) -> Point {
        let mut cue = self.balls[0].clone();
        cue.v = self.velocity();
        if speed(cue.v) < 0.01 {
            return cue.p;
        }
        let spin = Spin::launch(cue.v, self.tip);
        let limit = spin.distance_bound(cue.v);
        let branch_limit = (self.area.width() * 0.30).min(400.0);
        let draw = |out: &mut Vec<Primitive>, leg: &Leg| {
            if show_line {
                for points in leg.path.windows(2) {
                    dashed(out, points[0], points[1]);
                }
            }
        };
        let first = self.predict_leg(cue, 0, limit, None, spin);
        let endpoint = first.end.p;
        draw(out, &first);
        if show_line && first.contact {
            let next = self.predict_leg(
                first.end.clone(),
                0,
                branch_limit.min(first.spin.distance_bound(first.end.v)),
                first.other.as_ref().map(|(i, _)| *i),
                first.spin,
            );
            draw(out, &next);
            if let Some((index, ball)) = first.other {
                let end = self.predict_leg(
                    ball.clone(),
                    index,
                    branch_limit.min(speed(ball.v).powi(2) / (2.0 * FRICTION)),
                    Some(0),
                    Spin::default(),
                );
                draw(out, &end);
            }
        }
        endpoint
    }
}
fn dashed(out: &mut Vec<Primitive>, from: Point, to: Point) {
    let length = from.distance(to);
    if length < 0.1 {
        return;
    }
    let mut at = 0.0;
    while at < length {
        let end = (at + 5.0_f32).min(length);
        let p = |d: f32| {
            Point::new(
                from.x + (to.x - from.x) * d / length,
                from.y + (to.y - from.y) * d / length,
            )
        };
        out.push(Primitive::Line {
            from: p(at),
            to: p(end),
            color: 0xb0a0a4aa,
            width: 1.0,
        });
        at += 10.0;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wheel_and_mouse_keyboard_aim_preserve_shoot_undo_and_tip_controls() {
        let mut default_game = Game::new(1280.0, 720.0);
        let mut guide = vec![];
        let endpoint = default_game.preview(&mut guide, true);
        assert!(endpoint.distance(default_game.balls[0].p) > 0.1 && !guide.is_empty());
        default_game.key(GameKey::Space, true);
        assert!(default_game.moving());
        let mut g = Game::new(1280.0, 720.0);
        g.score = 8;
        g.aim(Point::new(900.0, 350.0));
        assert!(g.needs_tick());
        g.key(GameKey::Left, true);
        g.key(GameKey::Left, false);
        assert_eq!(g.aim_point, Point::new(899.75, 350.0));
        let point = g.aim_point;
        g.wheel(60);
        assert!((g.power - 0.525).abs() < 0.00001);
        g.wheel(60);
        assert!((g.power - 0.55).abs() < 0.00001);
        g.wheel(-30);
        assert!((g.power - 0.5375).abs() < 0.00001);
        assert_eq!(g.aim_point, point);
        g.wheel(120000);
        assert_eq!(g.power, 1.0);
        g.wheel(-120000);
        assert_eq!(g.power, 0.0);
        g.key(GameKey::Shift, true);
        g.key(GameKey::Up, true);
        g.key(GameKey::Up, false);
        g.key(GameKey::Shift, false);
        assert_eq!(g.aim_point, point);
        assert!(g.tip > 0.0);
        g.wheel(1200);
        assert!(!g.moving());
        let snapshot = g
            .balls
            .iter()
            .map(|b| (b.p, b.v, b.live))
            .collect::<Vec<_>>();
        g.key(GameKey::Space, true);
        assert!(g.moving());
        g.update(0.05);
        let power = g.power;
        assert!(!g.wheel(120));
        assert!(!g.aim(Point::new(30.0, 40.0)));
        assert_eq!(g.power, power);
        g.key(GameKey::Space, false);
        g.key(GameKey::Space, true);
        assert!(!g.moving());
        assert_eq!(g.score, 8);
        assert_eq!(
            g.balls
                .iter()
                .map(|b| (b.p, b.v, b.live))
                .collect::<Vec<_>>(),
            snapshot
        );
        g.key(GameKey::Right, true);
        g.focus(false);
        assert!(!g.needs_tick());
        assert_eq!(g.power, power);
    }
    #[test]
    fn follow_and_draw_change_the_real_cue_path_after_a_ball_collision() {
        let run = |tip: f32| {
            let mut g = Game::new(1280.0, 720.0);
            for b in &mut g.balls {
                b.live = false;
            }
            g.balls[0] = Ball::new(Point::new(200.0, 360.0));
            g.balls[1] = Ball::new(Point::new(350.0, 360.0));
            g.aim_point = Point::new(1000.0, 360.0);
            g.power = 80.0 / 168.0;
            g.tip = tip;
            g.shoot();
            let mut reversed = false;
            for _ in 0..120 {
                g.update(STEP);
                reversed |= g.balls[0].v.x < -1.0;
            }
            assert_eq!(g.first, Some(1));
            (g.balls[0].p.x, reversed)
        };
        let low = run(-1.0);
        let centre = run(0.0);
        let high = run(1.0);
        assert!(low.1 && low.0 < centre.0 - 20.0);
        assert!(high.0 > centre.0 + 20.0);
    }
    #[test]
    fn hud_only_has_score_and_target_text() {
        let mut g = Game::new(1280.0, 720.0);
        g.score = 12;
        for (target, expected) in [
            (Target::Red, "红"),
            (Target::Color, "彩"),
            (Target::Clearing(2), "彩"),
        ] {
            g.target = target;
            let texts = g
                .scenery(Language::Chinese)
                .into_iter()
                .filter_map(|p| {
                    if let Primitive::Text { text, .. } = p {
                        Some(text)
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>();
            assert_eq!(texts, vec!["12".to_string(), expected.to_string()]);
        }
    }
    #[test]
    fn rack_and_rollback() {
        let mut g = Game::new(1280., 720.);
        assert_eq!(g.balls.len(), 22);
        for i in 0..22 {
            for j in i + 1..22 {
                assert!(g.balls[i].p.distance(g.balls[j].p) > g.radius * 2.0);
            }
        }
        let original = g.balls[0].p;
        g.power = 80.0 / 168.0;
        g.release();
        g.shoot();
        g.update(0.1);
        g.hide();
        assert_eq!(g.balls[0].p, original);
        assert!(!g.moving());
    }
    #[test]
    fn any_colour_scores_without_nomination_but_clearance_stays_ordered() {
        for index in 16..22 {
            let mut g = Game::new(1280.0, 720.0);
            g.target = Target::Color;
            assert!(
                g.scenery(Language::English)
                    .iter()
                    .any(|p| matches!(p,Primitive::Text{text,..} if text=="Colour"))
            );
            let cue = g.balls[0].p;
            g.aim(Point::new(cue.x + 200.0, cue.y));
            g.power = 50.0 / 168.0;
            g.release();
            g.shoot();
            g.first = Some(Game::value(index));
            g.potted = vec![index];
            g.balls[index].live = false;
            g.settle();
            assert_eq!(g.score, Game::value(index) as i32);
            assert!(g.balls[index].live);
            assert_eq!(g.target, Target::Red);
        }
        let mut g = Game::new(1280.0, 720.0);
        g.target = Target::Clearing(2);
        g.first = Some(3);
        g.potted = vec![17];
        g.balls[17].live = false;
        g.settle();
        assert_eq!(g.score, 0);
        g.target = Target::Color;
        g.first = Some(2);
        g.potted = vec![16, 21];
        g.settle();
        assert_eq!(g.score, 0);
    }
    #[test]
    fn scoring_fouls_and_clearance() {
        let mut g = Game::new(1280., 720.);
        g.first = Some(1);
        g.potted = vec![1, 2];
        g.balls[1].live = false;
        g.balls[2].live = false;
        g.settle();
        assert_eq!(g.score, 2);
        assert_eq!(g.target, Target::Color);
        g.first = Some(7);
        g.potted = vec![21];
        g.balls[21].live = false;
        g.settle();
        assert_eq!(g.score, 9);
        assert!(g.balls[21].live);
        assert_eq!(g.target, Target::Red);
        g.first = Some(7);
        g.potted = vec![0, 21];
        g.balls[0].live = false;
        g.balls[21].live = false;
        g.settle();
        assert_eq!(g.score, 9);
        assert!(g.balls[0].live && g.balls[21].live);
        for b in &mut g.balls[1..16] {
            b.live = false;
        }
        g.target = Target::Clearing(2);
        for v in 2..=7 {
            g.first = Some(v);
            g.potted = vec![v as usize + 14];
            g.balls[v as usize + 14].live = false;
            g.settle();
        }
        assert_eq!(g.target, Target::Done);
        assert_eq!(g.score, 36);
    }
    #[test]
    fn pockets_and_rest() {
        let mut g = Game::new(1280., 720.);
        g.snapshot = Some(Snapshot {
            balls: g.balls.clone(),
            score: 0,
            target: Target::Red,
        });
        g.first = Some(1);
        g.balls[1].p = g.pockets()[0];
        g.balls[1].v = Point::new(-20., 0.);
        g.update(STEP);
        assert!(!g.balls[1].live);
        assert_eq!(g.score, 1);
        assert!(!g.moving());
    }
    #[test]
    fn edge_layout_and_middle_pocket_entry() {
        for (w, h) in [
            (1280.0, 720.0),
            (1920.0, 1080.0),
            (3440.0, 1440.0),
            (1080.0, 1920.0),
        ] {
            let g = Game::new(w, h);
            assert_eq!(
                (g.area.left, g.area.top, g.area.right, g.area.bottom),
                (0.0, 0.0, w, h)
            );
            let pocket = g.pockets()[1];
            assert!(pocket.y < 0.0 && pocket.y + 2.0 * g.radius > 0.0);
            let mut ball = Ball::new(Point::new(w * 0.5, g.radius * 3.0));
            ball.v.y = -200.0;
            let mut result = Boundary::Clear;
            for _ in 0..100 {
                travel(&mut ball, FRICTION, STEP);
                result = Game::boundary(&mut ball, g.area, g.radius, &g.pockets());
                if result != Boundary::Clear {
                    break;
                }
            }
            assert!(result == Boundary::Pocket);
            ball = Ball::new(Point::new(w * 0.25, g.radius - 1.0));
            ball.v = Point::new(20.0, -100.0);
            assert!(Game::boundary(&mut ball, g.area, g.radius, &g.pockets()) == Boundary::Wall);
            assert!(ball.v.y > 0.0);
            assert_eq!(ball.v.x, 20.0);
        }
    }
    #[test]
    fn mixed_foul_never_scores_and_optional_penalty() {
        let mut g = Game::new(1280.0, 720.0);
        g.score = 10;
        g.first = Some(1);
        g.potted = vec![1, 21, 0];
        for &i in &g.potted {
            g.balls[i].live = false;
        }
        g.settle();
        assert_eq!(g.score, 10);
        assert!(!g.balls[1].live);
        assert!(g.balls[21].live && g.balls[0].live);
        g.foul_penalty = true;
        g.first = Some(7);
        g.potted.clear();
        g.settle();
        assert_eq!(g.score, 3);
    }
    #[test]
    fn strong_break_opens_the_red_rack() {
        let spread = |pull: f32| {
            let mut g = Game::new(1280.0, 720.0);
            let before = g.balls.clone();
            let cue = Point::new(200.0, 360.0);
            g.aim_point = Point::new(1000.0, 360.0);
            assert!(g.place_icon(0, cue));
            g.power = pull / 168.0;
            g.release();
            g.shoot();
            for _ in 0..360 {
                g.update(STEP);
            }
            let displaced = (1..16)
                .filter(|&i| {
                    !g.balls[i].live || g.balls[i].p.distance(before[i].p) > g.radius * 2.0
                })
                .count();
            let distance = (1..16)
                .map(|i| g.balls[i].p.distance(before[i].p))
                .sum::<f32>();
            (displaced, distance)
        };
        let gentle = spread(112.0);
        let strong = spread(168.0);
        assert!(strong.0 >= 8, "Only {} reds dispersed", strong.0);
        assert!(
            strong.1 > gentle.1 * 1.15,
            "Strong {} vs old {}",
            strong.1,
            gentle.1
        );
    }
    #[test]
    fn guide_scales_with_power_and_matches_first_impact() {
        let mut g = Game::new(1280.0, 720.0);
        for b in &mut g.balls {
            b.live = false;
        }
        g.balls[0] = Ball::new(Point::new(200.0, 300.0));
        g.aim_point = Point::new(1000.0, 300.0);
        g.balls[1] = Ball::new(Point::new(350.0, 300.0));
        g.power = 10.0 / 168.0;
        let mut short = vec![];
        g.preview(&mut short, true);
        g.power = 1.0;
        let mut long = vec![];
        g.preview(&mut long, true);
        assert!(long.len() > short.len());
        let mut body = g.balls[0].clone();
        body.v = g.velocity();
        assert!((speed(body.v) - MAX_SPEED).abs() < 0.01);
        let hit = g.predict_leg(body.clone(), 0, 320.0, None, Spin::launch(body.v, g.tip));
        assert_eq!(hit.other.as_ref().unwrap().0, 1);
        g.release();
        g.shoot();
        for _ in 0..100 {
            g.update(STEP);
            if g.first.is_some() {
                break;
            }
        }
        assert!(g.balls[0].v.distance(hit.end.v) < 0.01);
        assert!(g.balls[1].v.distance(hit.other.unwrap().1.v) < 0.01);
        g.hide();
        g.aim_line = false;
        assert!(!g.objects(&[], Language::English).iter().any(|p| matches!(
            p,
            Primitive::Line {
                color: 0xb0a0a4aa,
                ..
            }
        )));
        let mut wall = Ball::new(Point::new(60.0, 200.0));
        wall.v = Point::new(-400.0, 60.0);
        let hit = g.predict_leg(wall.clone(), 0, 100.0, None, Spin::launch(wall.v, g.tip));
        assert!(hit.contact && hit.other.is_none() && hit.end.v.x > 0.0);
    }
    #[test]
    fn stronger_shots_reach_distant_contact_and_extend_branch() {
        let mut g = Game::new(1280.0, 720.0);
        for b in &mut g.balls {
            b.live = false;
        }
        g.balls[0] = Ball::new(Point::new(200.0, 300.0));
        g.aim_point = Point::new(1000.0, 300.0);
        g.balls[1] = Ball::new(Point::new(850.0, 300.0));
        let endpoint = |out: &[Primitive]| {
            out.iter()
                .filter_map(|p| {
                    if let Primitive::Line { to, .. } = p {
                        Some(to.x)
                    } else {
                        None
                    }
                })
                .fold(0.0_f32, f32::max)
        };
        g.power = 50.0 / 168.0;
        let mut low = vec![];
        g.preview(&mut low, true);
        assert!(
            endpoint(&low) < 810.0,
            "weak shot must not invent an impact"
        );
        g.power = 75.0 / 168.0;
        let mut medium = vec![];
        g.preview(&mut medium, true);
        assert!(
            endpoint(&medium) > 850.0,
            "guide should reach the far ball and show its path"
        );
        g.power = 1.0;
        let mut high = vec![];
        g.preview(&mut high, true);
        assert!(
            endpoint(&high) > endpoint(&medium) + 100.0,
            "high {} medium {}",
            endpoint(&high),
            endpoint(&medium)
        );
        assert!(endpoint(&high) <= 850.0 + 400.0);
    }
    #[test]
    fn placement_preserves_rules_and_edge_aim_reaches_full_power() {
        let mut default_game = Game::new(1280.0, 720.0);
        let mut guide = vec![];
        let endpoint = default_game.preview(&mut guide, true);
        assert!(endpoint.distance(default_game.balls[0].p) > 0.1 && !guide.is_empty());
        default_game.key(GameKey::Space, true);
        assert!(default_game.moving());
        let mut g = Game::new(1280.0, 720.0);
        g.score = 8;
        let target = g.target;
        let original = g.balls[1].p;
        assert!(!g.place_icon(1, g.balls[2].p));
        assert_eq!(g.balls[1].p, original);
        assert!(!g.place_icon(1, Point::new(0.0, 0.0)));
        assert!(g.place_icon(1, Point::new(600.0, 600.0)));
        assert_eq!(g.score, 8);
        assert_eq!(g.target, target);
        for (at, delta) in [
            (Point::new(g.radius, 300.0), Point::new(-168.0, 0.0)),
            (Point::new(1280.0 - g.radius, 300.0), Point::new(168.0, 0.0)),
            (Point::new(500.0, g.radius), Point::new(0.0, -168.0)),
            (Point::new(500.0, 720.0 - g.radius), Point::new(0.0, 168.0)),
        ] {
            g.cancel();
            assert!(g.place_icon(0, at));
            g.aim(Point::new(at.x - delta.x, at.y - delta.y));
            g.wheel(2400);
            assert!((speed(g.velocity()) - MAX_SPEED).abs() < 0.01);
        }
    }
}
