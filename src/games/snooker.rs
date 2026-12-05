use super::table_physics::*;
use crate::shared::language::{Language, Text};
use crate::shared::{Icon, Point, Primitive};
use std::sync::Arc;
const MAX_SPEED: f32 = 1050.0;
const MAX_PULL: f32 = 168.0;
const FRICTION: f32 = 95.0;
const COLORS: [u32; 8] = [
    0xfff4f4f5, 0xffdf424c, 0xffeccb48, 0xff51a876, 0xff966440, 0xff498bda, 0xffe78bba, 0xff17171d,
];
#[derive(Clone, Copy, Debug, Default)]
enum Feedback {
    #[default]
    None,
    Points(i32),
    Foul(i32),
}
impl Feedback {
    fn text(self, language: Language) -> String {
        match self {
            Self::None => String::new(),
            Self::Points(n) => format!("+{n}"),
            Self::Foul(0) => language.text(Text::Foul).into(),
            Self::Foul(n) => language.format(Text::FoulPenalty, &[&n]),
        }
    }
}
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
    aiming: bool,
    start: Point,
    pointer: Point,
    accumulator: f32,
    snapshot: Option<Snapshot>,
    first: Option<u8>,
    potted: Vec<usize>,
    message: Feedback,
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
            aiming: false,
            start: Point::default(),
            pointer: Point::default(),
            accumulator: 0.0,
            snapshot: None,
            first: None,
            potted: vec![],
            message: Feedback::None,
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
    pub fn hide(&mut self) {
        self.cancel();
        if let Some(s) = self.snapshot.take() {
            self.balls = s.balls;
            self.score = s.score;
            self.target = s.target;
        }
        self.accumulator = 0.0;
    }
    pub fn cancel(&mut self) -> bool {
        let was = self.aiming;
        self.aiming = false;
        was
    }
    pub fn movable_icons(&self) -> Vec<crate::shared::placement::MovableIcon> {
        if self.moving() || self.aiming {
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
        if self.moving() || self.aiming || self.balls.get(id).is_none_or(|b| !b.live) {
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
    pub fn begin(&mut self, p: Point) -> bool {
        if self.moving() || self.target == Target::Done {
            return false;
        }
        if p.distance(self.balls[0].p) > self.radius {
            return false;
        }
        self.start = p;
        self.pointer = p;
        self.aiming = true;
        true
    }
    pub fn aim(&mut self, p: Point) -> bool {
        if self.aiming {
            self.pointer = p;
            true
        } else {
            false
        }
    }
    fn velocity(&self) -> Point {
        let dx = self.start.x - self.pointer.x;
        let dy = self.start.y - self.pointer.y;
        let factor = (MAX_SPEED / MAX_PULL) * (MAX_PULL / dx.hypot(dy).max(MAX_PULL));
        Point::new(dx * factor, dy * factor)
    }
    pub fn release(&mut self) {
        if !self.aiming {
            return;
        }
        self.aiming = false;
        if self.start.distance(self.pointer) < 4.0 {
            return;
        }
        self.snapshot = Some(Snapshot {
            balls: self.balls.clone(),
            score: self.score,
            target: self.target,
        });
        self.first = None;
        self.potted.clear();
        self.message = Feedback::None;
        self.accumulator = 0.0;
        self.balls[0].v = self.velocity();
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
                    travel(b, FRICTION, dt);
                    if Self::boundary(b, self.area, self.radius, &pockets) == Boundary::Pocket {
                        b.live = false;
                        b.v = Point::default();
                        self.potted.push(i);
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
            if !moving(&self.balls) {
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
                self.message = Feedback::Foul(penalty.into());
            } else {
                self.message = Feedback::Foul(0);
            }
        } else {
            self.score += points;
            self.message = if points > 0 {
                Feedback::Points(points)
            } else {
                Feedback::None
            };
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
        let target = if self.target == Target::Done {
            language.text(Text::SnookerFinished).into()
        } else if self.target == Target::Color {
            language.text(Text::AnyColour).into()
        } else {
            let colors = [
                Text::Red,
                Text::Red,
                Text::Yellow,
                Text::Green,
                Text::Brown,
                Text::Blue,
                Text::Pink,
                Text::Black,
            ];
            language.format(
                Text::Target,
                &[&language.text(colors[self.wanted() as usize])],
            )
        };
        out.push(label(
            Point::new(
                self.area.left + (self.radius * 2.5).max(64.0),
                self.area.top + 12.0,
            ),
            format!(
                "{}    {}    {}",
                self.score,
                target,
                self.message.text(language)
            ),
        ));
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
        if self.aiming && self.aim_line {
            self.preview(&mut out);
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
    fn predict_leg(&self, mut body: Ball, index: usize, limit: f32, skip: Option<usize>) -> Leg {
        let mut distance = 0.0;
        for _ in 0..6000 {
            if speed(body.v) < 0.01 || distance >= limit {
                break;
            }
            let old = body.p;
            let dt = STEP / ((speed(body.v) * STEP / (self.radius * 0.5)).ceil().max(1.0));
            travel(&mut body, FRICTION, dt);
            let step = old.distance(body.p);
            if distance + step > limit && step > 0.0 {
                let f = (limit - distance) / step;
                body.p = Point::new(
                    old.x + (body.p.x - old.x) * f,
                    old.y + (body.p.y - old.y) * f,
                );
            }
            distance += step;
            match Self::boundary(&mut body, self.area, self.radius, &self.pockets()) {
                Boundary::Pocket => {
                    return Leg {
                        end: body,
                        other: None,
                        contact: false,
                    };
                }
                Boundary::Wall => {
                    return Leg {
                        end: body,
                        other: None,
                        contact: true,
                    };
                }
                Boundary::Clear => {}
            }
            for (i, other) in self.balls.iter().enumerate() {
                if i == index || Some(i) == skip || !other.live {
                    continue;
                }
                let mut pair = [body.clone(), other.clone()];
                if !collide(&mut pair, self.radius, 0.96).is_empty() {
                    return Leg {
                        end: pair[0].clone(),
                        other: Some((i, pair[1].clone())),
                        contact: true,
                    };
                }
            }
        }
        Leg {
            end: body,
            other: None,
            contact: false,
        }
    }
    fn preview(&self, out: &mut Vec<Primitive>) {
        let mut cue = self.balls[0].clone();
        cue.v = self.velocity();
        let stopping_distance = |v: Point| speed(v).powi(2) / (2.0 * FRICTION);
        let limit = (self.area.width().hypot(self.area.height()) * 0.85)
            .min(1800.0)
            .min(stopping_distance(cue.v));
        let branch_limit = (self.area.width() * 0.30).min(400.0);
        let first = self.predict_leg(cue.clone(), 0, limit, None);
        dashed(out, cue.p, first.end.p);
        if first.contact {
            let start = first.end.p;
            let next = self.predict_leg(
                first.end.clone(),
                0,
                branch_limit.min(stopping_distance(first.end.v)),
                first.other.as_ref().map(|(i, _)| *i),
            );
            dashed(out, start, next.end.p);
            if let Some((index, ball)) = first.other {
                let end = self.predict_leg(
                    ball.clone(),
                    index,
                    branch_limit.min(stopping_distance(ball.v)),
                    Some(0),
                );
                dashed(out, ball.p, end.end.p);
            }
        }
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
    fn existing_feedback_changes_language_without_replaying_shot() {
        let mut g = Game::new(1280.0, 720.0);
        g.message = Feedback::Foul(4);
        g.score = -4;
        for (language, expected) in [
            (Language::Chinese, "犯规，扣 4 分"),
            (Language::English, "Foul −4"),
        ] {
            assert!(
                g.scenery(language)
                    .iter()
                    .any(|p| matches!(p,Primitive::Text{text,..} if text.contains(expected)))
            );
            assert_eq!(g.score, -4);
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
        assert!(g.begin(original));
        g.aim(Point::new(original.x - 80., original.y));
        g.release();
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
                    .any(|p| matches!(p,Primitive::Text{text,..} if text.contains("Any colour")))
            );
            let cue = g.balls[0].p;
            assert!(g.begin(cue));
            g.aim(Point::new(cue.x - 50.0, cue.y));
            g.release();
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
        assert!(matches!(g.message, Feedback::Foul(_)));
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
            assert!(g.place_icon(0, cue));
            g.begin(cue);
            g.aim(Point::new(cue.x - pull, cue.y));
            g.release();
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
        let strong = spread(MAX_PULL);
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
        g.balls[1] = Ball::new(Point::new(350.0, 300.0));
        assert!(g.begin(g.balls[0].p));
        g.aim(Point::new(190.0, 300.0));
        let mut short = vec![];
        g.preview(&mut short);
        g.aim(Point::new(200.0 - MAX_PULL, 300.0));
        let mut long = vec![];
        g.preview(&mut long);
        assert!(long.len() > short.len());
        let mut body = g.balls[0].clone();
        body.v = g.velocity();
        assert!((speed(body.v) - MAX_SPEED).abs() < 0.01);
        let hit = g.predict_leg(body, 0, 320.0, None);
        assert_eq!(hit.other.as_ref().unwrap().0, 1);
        g.release();
        for _ in 0..100 {
            g.update(STEP);
            if g.first.is_some() {
                break;
            }
        }
        assert!(g.balls[0].v.distance(hit.end.v) < 0.01);
        assert!(g.balls[1].v.distance(hit.other.unwrap().1.v) < 0.01);
        g.hide();
        g.begin(g.balls[0].p);
        g.aim_line = false;
        assert!(
            !g.objects(&[], Language::English)
                .iter()
                .any(|p| matches!(p, Primitive::Line { .. }))
        );
        let mut wall = Ball::new(Point::new(60.0, 200.0));
        wall.v = Point::new(-400.0, 60.0);
        let hit = g.predict_leg(wall, 0, 100.0, None);
        assert!(hit.contact && hit.other.is_none() && hit.end.v.x > 0.0);
    }
    #[test]
    fn stronger_shots_reach_distant_contact_and_extend_branch() {
        let mut g = Game::new(1280.0, 720.0);
        for b in &mut g.balls {
            b.live = false;
        }
        g.balls[0] = Ball::new(Point::new(200.0, 300.0));
        g.balls[1] = Ball::new(Point::new(850.0, 300.0));
        g.begin(g.balls[0].p);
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
        g.aim(Point::new(150.0, 300.0));
        let mut low = vec![];
        g.preview(&mut low);
        assert!(
            endpoint(&low) < 810.0,
            "weak shot must not invent an impact"
        );
        g.aim(Point::new(140.0, 300.0));
        let mut medium = vec![];
        g.preview(&mut medium);
        assert!(
            endpoint(&medium) > 850.0,
            "guide should reach the far ball and show its path"
        );
        g.aim(Point::new(200.0 - MAX_PULL, 300.0));
        let mut high = vec![];
        g.preview(&mut high);
        assert!(endpoint(&high) > endpoint(&medium) + 100.0);
        assert!(endpoint(&high) <= 850.0 + 400.0);
    }
    #[test]
    fn placement_preserves_rules_and_edge_aim_reaches_full_power() {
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
            (Point::new(g.radius, 300.0), Point::new(-MAX_PULL, 0.0)),
            (
                Point::new(1280.0 - g.radius, 300.0),
                Point::new(MAX_PULL, 0.0),
            ),
            (Point::new(500.0, g.radius), Point::new(0.0, -MAX_PULL)),
            (
                Point::new(500.0, 720.0 - g.radius),
                Point::new(0.0, MAX_PULL),
            ),
        ] {
            g.cancel();
            assert!(g.place_icon(0, at));
            assert!(g.begin(at));
            g.aim(Point::new(at.x + delta.x, at.y + delta.y));
            assert!((speed(g.velocity()) - MAX_SPEED).abs() < 0.01);
        }
    }
}
