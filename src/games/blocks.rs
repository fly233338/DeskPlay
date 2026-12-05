use crate::shared::language::{Language, Text};
use crate::shared::{GameKey, Icon, Point, Primitive, random::Random};
use std::sync::Arc;
const W: usize = 12;
const H: usize = 20;
const SHAPES: [[(i32, i32); 4]; 7] = [
    [(0, 1), (1, 1), (2, 1), (3, 1)],
    [(1, 0), (2, 0), (1, 1), (2, 1)],
    [(1, 0), (0, 1), (1, 1), (2, 1)],
    [(1, 0), (2, 0), (0, 1), (1, 1)],
    [(0, 0), (1, 0), (1, 1), (2, 1)],
    [(0, 0), (0, 1), (1, 1), (2, 1)],
    [(2, 0), (0, 1), (1, 1), (2, 1)],
];
const COLORS: [u32; 7] = [
    0xff64dbe8, 0xffedcc65, 0xffb58bea, 0xff7bd999, 0xffed8190, 0xff729fea, 0xffeeb072,
];
#[derive(Clone, Copy)]
struct Piece {
    kind: usize,
    rotation: usize,
    x: i32,
    y: i32,
}
impl Piece {
    fn cells(self) -> [(i32, i32); 4] {
        SHAPES[self.kind].map(|(mut x, mut y)| {
            if self.kind != 1 {
                let edge = if self.kind == 0 { 3 } else { 2 };
                for _ in 0..self.rotation {
                    (x, y) = (edge - y, x);
                }
            }
            (x + self.x, y + self.y)
        })
    }
}
struct Fragment {
    p: Point,
    v: Point,
    life: f32,
    color: u32,
}
pub struct Game {
    width: f32,
    height: f32,
    board: [[Option<usize>; W]; H],
    piece: Piece,
    next: usize,
    bag: Vec<usize>,
    rng: Random,
    pub score: u32,
    lines: u32,
    over: bool,
    paused: bool,
    held: [bool; 5],
    repeat: f32,
    gravity: f32,
    lock: f32,
    resets: u8,
    fragments: Vec<Fragment>,
    clearing: u32,
    clear_time: f32,
    feedback: Option<(u32, u32)>,
    feedback_time: f32,
}
impl Game {
    pub fn new(width: f32, height: f32) -> Self {
        let mut g = Self {
            width,
            height,
            board: [[None; W]; H],
            piece: Piece {
                kind: 0,
                rotation: 0,
                x: W as i32 / 2 - 2,
                y: 0,
            },
            next: 0,
            bag: vec![],
            rng: Random::fresh(),
            score: 0,
            lines: 0,
            over: false,
            paused: false,
            held: [false; 5],
            repeat: 0.0,
            gravity: 0.0,
            lock: 0.0,
            resets: 0,
            fragments: vec![],
            clearing: 0,
            clear_time: 0.0,
            feedback: None,
            feedback_time: 0.0,
        };
        g.next = g.take();
        g.spawn();
        g
    }
    fn take(&mut self) -> usize {
        if self.bag.is_empty() {
            self.bag.extend(0..7);
            for i in (1..7).rev() {
                let j = self.rng.next() as usize % (i + 1);
                self.bag.swap(i, j);
            }
        }
        self.bag.pop().unwrap()
    }
    fn spawn(&mut self) {
        self.piece = Piece {
            kind: self.next,
            rotation: 0,
            x: W as i32 / 2 - 2,
            y: 0,
        };
        self.next = self.take();
        self.gravity = 0.0;
        self.lock = 0.0;
        self.resets = 0;
        self.over = !self.fits(self.piece);
    }
    fn fits(&self, p: Piece) -> bool {
        p.cells().iter().all(|&(x, y)| {
            x >= 0
                && x < W as i32
                && y >= 0
                && y < H as i32
                && self.board[y as usize][x as usize].is_none()
        })
    }
    fn grounded(&self) -> bool {
        !self.fits(Piece {
            y: self.piece.y + 1,
            ..self.piece
        })
    }
    fn shift(&mut self, dx: i32, dy: i32) -> bool {
        let p = Piece {
            x: self.piece.x + dx,
            y: self.piece.y + dy,
            ..self.piece
        };
        if !self.fits(p) {
            return false;
        }
        let grounded = self.grounded();
        self.piece = p;
        if grounded && dx != 0 && self.resets < 8 {
            self.lock = 0.0;
            self.resets += 1;
        }
        true
    }
    fn rotate(&mut self) {
        let grounded = self.grounded();
        for dx in [0, -1, 1, -2, 2] {
            let p = Piece {
                x: self.piece.x + dx,
                rotation: (self.piece.rotation + 1) % 4,
                ..self.piece
            };
            if self.fits(p) {
                self.piece = p;
                if grounded && self.resets < 8 {
                    self.lock = 0.0;
                    self.resets += 1;
                }
                break;
            }
        }
    }
    fn layout(&self) -> (f32, Point) {
        let cell = ((self.height - 96.0) / 20.0)
            .min((self.width - 160.0) / (W as f32 + 4.0))
            .clamp(4.0, 40.0);
        (
            cell,
            Point::new(
                (self.width - W as f32 * cell) * 0.5,
                (self.height - 20.0 * cell) * 0.5 + 16.0,
            ),
        )
    }
    fn lock_piece(&mut self) {
        for (x, y) in self.piece.cells() {
            self.board[y as usize][x as usize] = Some(self.piece.kind);
        }
        let (cell, origin) = self.layout();

        let mut cleared = 0;
        for (y, row) in self.board.iter().enumerate() {
            if row.iter().all(Option::is_some) {
                cleared += 1;
                self.clearing |= 1 << y;
                for (x, kind) in row.iter().enumerate() {
                    for _ in 0..3 {
                        self.fragments.push(Fragment {
                            p: Point::new(
                                origin.x + (x as f32 + 0.5) * cell,
                                origin.y + (y as f32 + 0.5) * cell,
                            ),
                            v: Point::new(
                                self.rng.signed() * 85.0,
                                self.rng.signed() * 75.0 - 35.0,
                            ),
                            life: 0.4,
                            color: COLORS[kind.unwrap()],
                        });
                    }
                }
            }
        }
        if cleared == 0 {
            self.spawn();
        } else {
            self.clear_time = 0.12;
            self.held = [false; 5];
        }
    }
    fn finish_clear(&mut self) {
        if self.clearing == 0 {
            return;
        }
        let count = self.clearing.count_ones();
        let kept = self
            .board
            .iter()
            .enumerate()
            .filter(|(y, _)| self.clearing & (1 << y) == 0)
            .map(|(_, row)| *row)
            .collect::<Vec<_>>();
        self.board = [[None; W]; H];
        for (i, row) in kept.into_iter().enumerate() {
            self.board[count as usize + i] = row;
        }
        let points = [0, 100, 300, 500, 800][count as usize] * (self.lines / 10 + 1);
        self.score += points;
        self.lines += count;
        self.feedback = Some((count, points));
        self.feedback_time = 1.1;
        self.clearing = 0;
        self.clear_time = 0.0;
        self.spawn();
    }
    pub fn key(&mut self, key: GameKey, down: bool) {
        if key == GameKey::Shift {
            return;
        }
        let i = key as usize;
        if !down {
            self.held[i] = false;
            return;
        }
        if self.paused || self.over || self.clearing != 0 || self.held[i] {
            return;
        }
        self.held[i] = true;
        match key {
            GameKey::Shift => {}
            GameKey::Left => {
                self.shift(-1, 0);
                self.repeat = 0.18;
            }
            GameKey::Right => {
                self.shift(1, 0);
                self.repeat = 0.18;
            }
            GameKey::Up => self.rotate(),
            GameKey::Down => {
                self.shift(0, 1);
            }
            GameKey::Space => {
                while self.shift(0, 1) {}
                self.lock_piece();
            }
        }
    }
    pub fn focus(&mut self, focused: bool) {
        self.paused = !focused;
        self.held = [false; 5];
        self.repeat = 0.0;
    }
    pub fn needs_tick(&self) -> bool {
        !self.paused && (!self.over || !self.fragments.is_empty() || self.feedback_time > 0.0)
    }
    pub fn update(&mut self, dt: f32) {
        if self.paused {
            return;
        }
        let dt = dt.clamp(0.0, 0.05);
        for f in &mut self.fragments {
            f.life -= dt;
            f.p.x += f.v.x * dt;
            f.p.y += f.v.y * dt;
            f.v.y += 150.0 * dt;
        }
        self.fragments.retain(|f| f.life > 0.0);
        self.feedback_time = (self.feedback_time - dt).max(0.0);
        if self.clearing != 0 {
            self.clear_time -= dt;
            if self.clear_time <= 0.0 {
                self.finish_clear();
            }
            return;
        }

        if self.over {
            return;
        }
        self.repeat -= dt;
        if self.repeat <= 0.0 {
            let dx = i32::from(self.held[1]) - i32::from(self.held[0]);
            if dx != 0 {
                self.shift(dx, 0);
            }
            self.repeat = 0.055;
        }
        self.gravity += dt;
        let interval = if self.held[3] {
            0.035
        } else {
            (0.75 * 0.82f32.powi((self.lines / 10) as i32)).max(0.08)
        };
        if self.gravity >= interval {
            self.gravity -= interval;
            self.shift(0, 1);
        }
        if self.grounded() {
            self.lock += dt;
            if self.lock >= 0.4 {
                self.lock_piece();
            }
        } else {
            self.lock = 0.0;
        }
    }
    pub fn begin(&mut self, _: Point) -> bool {
        false
    }
    pub fn aim(&mut self, _: Point) -> bool {
        false
    }
    pub fn release(&mut self) {}
    pub fn cancel(&mut self) -> bool {
        self.held = [false; 5];
        false
    }
    pub fn hide(&mut self) {
        self.focus(false);
    }
    pub fn restart(&mut self) {
        let paused = self.paused;
        *self = Self::new(self.width, self.height);
        self.paused = paused;
    }
    pub fn resize(&mut self, w: f32, h: f32) {
        if self.dimensions() != (w, h) {
            let paused = self.paused;
            *self = Self::new(w, h);
            self.paused = paused;
        }
    }
    pub fn dimensions(&self) -> (f32, f32) {
        (self.width, self.height)
    }
    pub fn scenery(&self, _language: Language) -> Vec<Primitive> {
        vec![]
    }
    pub fn objects(&self, icons: &[Arc<Icon>], language: Language) -> Vec<Primitive> {
        let (c, o) = self.layout();
        let mut out = vec![];
        let mut block = |x: f32, y: f32, kind: usize| {
            let at = Point::new(o.x + x * c + 2.0, o.y + y * c + 2.0);
            if let Some(image) = icons.get(kind % icons.len().max(1)) {
                out.push(Primitive::Image {
                    at,
                    size: Point::new(c - 4.0, c - 4.0),
                    image: image.clone(),
                });
            } else {
                out.push(Primitive::Circle {
                    center: Point::new(at.x + c * 0.5 - 2.0, at.y + c * 0.5 - 2.0),
                    radius: c * 0.42,
                    color: COLORS[kind],
                    width: 0.0,
                });
            }
        };
        for (y, row) in self.board.iter().enumerate() {
            for (x, kind) in row.iter().enumerate() {
                if let Some(k) = kind {
                    block(x as f32, y as f32, *k);
                }
            }
        }
        if !self.over && self.clearing == 0 {
            for (x, y) in self.piece.cells() {
                block(x as f32, y as f32, self.piece.kind);
            }
        }
        for (x, y) in SHAPES[self.next] {
            block(W as f32 + 1.0 + x as f32, 2.0 + y as f32, self.next);
        }
        for y in 0..H {
            if self.clearing & (1 << y) != 0 {
                out.push(Primitive::Line {
                    from: Point::new(o.x, o.y + (y as f32 + 0.5) * c),
                    to: Point::new(o.x + W as f32 * c, o.y + (y as f32 + 0.5) * c),
                    color: 0x70707070,
                    width: c * 0.85,
                });
            }
        }
        if self.feedback_time > 0.0
            && let Some((lines, points)) = self.feedback
        {
            out.push(Primitive::Text {
                at: Point::new(o.x, o.y + H as f32 * c + 6.0),
                text: language.format(Text::StackCleared, &[&lines, &points]),
                size: 15.0,
            });
        }
        for f in &self.fragments {
            let a = (f.life / 0.4 * 255.0) as u32;
            let ch = |shift: u32| ((f.color >> shift) & 255) * a / 255;
            out.push(Primitive::Circle {
                center: f.p,
                radius: 2.5,
                color: a << 24 | ch(16) << 16 | ch(8) << 8 | ch(0),
                width: 0.0,
            });
        }
        out.push(Primitive::Text {
            at: Point::new(o.x, o.y - 30.0),
            text: language.format(Text::Score, &[&self.score]),
            size: 16.0,
        });
        out.push(Primitive::Text {
            at: Point::new(o.x + (W as f32 + 1.0) * c, o.y),
            text: language.text(Text::NextPiece).into(),
            size: 14.0,
        });
        out.push(Primitive::Text {
            at: Point::new(64.0, 16.0),
            text: if self.over {
                language.text(Text::StackOver)
            } else if self.paused {
                language.text(Text::StackPaused)
            } else {
                language.text(Text::StackControls)
            }
            .into(),
            size: 14.0,
        });
        out.push(Primitive::Text {
            at: Point::new(64.0, 42.0),
            text: language.text(Text::StackRule).into(),
            size: 13.0,
        });
        out
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn four_lines_lock_delay_and_blocked_rotation() {
        let mut g = Game::new(1280.0, 720.0);
        for row in g.board.iter_mut().skip(16) {
            *row = [Some(1); W];
            row[5] = None;
        }
        g.piece = Piece {
            kind: 0,
            rotation: 1,
            x: 3,
            y: 16,
        };
        assert!(g.fits(g.piece));
        g.lock_piece();
        g.finish_clear();
        assert_eq!(g.score, 800);
        assert_eq!(g.lines, 4);
        assert!(g.board.iter().flatten().all(Option::is_none));
        g.piece = Piece {
            kind: 1,
            rotation: 0,
            x: 3,
            y: 18,
        };
        for _ in 0..7 {
            g.update(0.05);
        }
        assert!(g.board.iter().flatten().all(Option::is_none));
        for _ in 0..3 {
            g.update(0.05);
        }
        assert_eq!(g.board.iter().flatten().filter(|c| c.is_some()).count(), 4);
        g.board = [[Some(1); W]; H];
        g.piece = Piece {
            kind: 2,
            rotation: 0,
            x: 3,
            y: 0,
        };
        for (x, y) in g.piece.cells() {
            g.board[y as usize][x as usize] = None;
        }
        g.rotate();
        assert_eq!(g.piece.rotation, 0);
    }
    #[test]
    fn twelve_columns_clear_after_feedback_without_buffered_input() {
        let mut g = Game::new(1280.0, 720.0);
        assert_eq!(W, 12);
        g.board[19] = [Some(0); W];
        g.board[19][4] = None;
        g.board[19][5] = None;
        g.piece = Piece {
            kind: 1,
            rotation: 0,
            x: 3,
            y: 18,
        };
        g.lock_piece();
        assert!(g.clearing != 0);
        assert_eq!(g.score, 0);
        let x = g.piece.x;
        g.key(GameKey::Right, true);
        g.key(GameKey::Space, true);
        assert_eq!(g.piece.x, x);
        for _ in 0..3 {
            g.update(0.05);
        }
        assert_eq!(g.score, 100);
        assert_eq!(g.clearing, 0);
        assert_eq!(g.feedback, Some((1, 100)));
        assert!(g.held.iter().all(|held| !*held));
    }
    #[test]
    fn bag_and_bounds() {
        let mut g = Game::new(1280.0, 720.0);
        g.bag.clear();
        let mut bag = (0..7).map(|_| g.take()).collect::<Vec<_>>();
        bag.sort();
        assert_eq!(bag, (0..7).collect::<Vec<_>>());
        for _ in 0..20 {
            g.shift(-1, 0);
        }
        assert!(g.fits(g.piece));
        for _ in 0..4 {
            g.rotate();
            assert!(g.fits(g.piece));
        }
    }
    #[test]
    fn clear_score_topout_and_pause() {
        let mut g = Game::new(1280.0, 720.0);
        g.board[19] = [Some(0); W];
        g.board[19][4] = None;
        g.board[19][5] = None;
        g.piece = Piece {
            kind: 1,
            rotation: 0,
            x: 3,
            y: 18,
        };
        g.lock_piece();
        g.finish_clear();
        assert_eq!(g.score, 100);
        assert_eq!(g.lines, 1);
        g.focus(false);
        let y = g.piece.y;
        g.key(GameKey::Down, true);
        g.update(10.0);
        assert_eq!(g.piece.y, y);
        assert!(!g.needs_tick());
        g.board = [[Some(1); W]; H];
        g.spawn();
        assert!(g.over);
    }
    #[test]
    fn hard_drop_and_key_release() {
        let mut g = Game::new(1280.0, 720.0);
        g.key(GameKey::Space, true);
        assert_eq!(g.board.iter().flatten().filter(|x| x.is_some()).count(), 4);
        g.key(GameKey::Space, true);
        assert_eq!(g.board.iter().flatten().filter(|x| x.is_some()).count(), 4);
        g.focus(false);
        g.focus(true);
        assert!(g.held.iter().all(|x| !*x));
    }
}
