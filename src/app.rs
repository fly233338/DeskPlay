use crate::{
    games::icon_hoop::{Game, Phase, RADIUS},
    shared::{Dot, Icon, Point},
};

pub struct App {
    pub visible: bool,
    starting: bool,
    pub game: Game,
    pub icons: Vec<Icon>,
    pub dots: Vec<Dot>,
    pending_icons: Option<Vec<Icon>>,
    sprite_shot: Option<u64>,
    scene_key: Option<(u32, bool)>,
}

impl App {
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            visible: false,
            starting: false,
            game: Game::new(width, height),
            icons: Vec::new(),
            dots: Vec::with_capacity(120),
            pending_icons: None,
            sprite_shot: None,
            scene_key: None,
        }
    }
    pub fn hide(&mut self) {
        self.visible = false;
        self.starting = false;
        self.game.reset();
    }
    pub fn resume(&mut self, width: f32, height: f32) {
        self.game.resize(width, height);
        self.scene_key = None;
        self.sprite_shot = None;
        self.visible = true;
        self.starting = false;
    }
    pub fn frame(&mut self) -> (Point, f32) {
        self.game.trajectory(&mut self.dots);
        (self.game.position, RADIUS)
    }
    fn render(
        &mut self,
        platform: &mut crate::platform::windows::Platform,
    ) -> windows::core::Result<()> {
        if self.game.phase == Phase::Ready
            && let Some(icons) = self.pending_icons.take()
        {
            self.icons = icons;
            self.sprite_shot = None;
        }
        if self.sprite_shot != Some(self.game.shot_id) {
            let icon = if self.icons.is_empty() {
                None
            } else {
                self.icons
                    .get((self.game.shot_id - 1) as usize % self.icons.len())
            };
            platform.set_icon(icon);
            self.sprite_shot = Some(self.game.shot_id);
        }
        let key = (self.game.score, self.game.feedback());
        if self.scene_key != Some(key) {
            platform.set_scene(&self.game.scenery())?;
            self.scene_key = Some(key);
        }
        let (position, radius) = self.frame();
        platform.draw(position, radius, &self.dots)
    }
}

pub fn run() -> windows::core::Result<()> {
    use crate::platform::windows::{Event, Platform};
    use std::time::Instant;
    let mut platform = Platform::new()?;
    let (width, height) = platform.dimensions();
    let mut app = App::new(width, height);
    let mut last_tick = Instant::now();
    loop {
        let event = platform.next_event()?;
        match event {
            Event::Quit => break,
            Event::Play => {
                app.hide();
                platform.hide();
                app.starting = true;
                platform.status("Opening…");
                if platform.show_desktop().is_err() {
                    app.starting = false;
                    platform.finish_start(true);
                }
            }
            Event::StartExpired if app.starting => {
                app.starting = false;
                platform.finish_start(true);
            }
            Event::Foreground if app.starting => {}
            Event::Toggle if !app.visible && !app.starting => {
                if platform.prepare_game()? {
                    let (w, h) = platform.dimensions();
                    app.resume(w, h);
                    platform.refresh_icons();
                    platform.status("Playing");
                }
            }
            Event::Hide | Event::Toggle | Event::Environment => {
                app.hide();
                platform.hide();
                platform.status("Hidden");
            }
            Event::Foreground if app.visible && !platform.desktop_available() => {
                app.hide();
                platform.hide();
                platform.status("Hidden");
            }
            Event::Restart if app.visible => {
                app.game.restart();
                platform.release_capture();
                platform.animate(false)?;
            }
            Event::Down(point) if app.visible => {
                if app.game.begin(point) {
                    platform.capture();
                }
            }
            Event::Move(point) if app.visible && app.game.phase == Phase::Aiming => {
                app.game.aim(point)
            }
            Event::Up(point) if app.visible && app.game.phase == Phase::Aiming => {
                app.game.aim(point);
                app.game.release();
                platform.release_capture();
                last_tick = Instant::now();
                platform.animate(app.game.phase == Phase::Flying)?;
            }
            Event::Cancel if app.game.phase == Phase::Aiming => {
                app.game.reset();
                platform.release_capture();
            }
            Event::Tick if app.visible && app.game.phase == Phase::Flying => {
                let now = Instant::now();
                app.game.update(now.duration_since(last_tick).as_secs_f32());
                last_tick = now;
                platform.animate(app.game.phase == Phase::Flying)?;
            }
            Event::Icons(icons) => {
                app.pending_icons = Some(icons);
            }
            _ => continue,
        }
        if app.starting && platform.desktop_is_foreground() {
            platform.finish_start(false);
            app.starting = false;
            if platform.prepare_game()? {
                let (w, h) = platform.dimensions();
                app.resume(w, h);
                platform.refresh_icons();
                platform.status("Playing");
            }
        }
        if app.visible {
            app.render(&mut platform)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn export_game_preview() {
        let mut game = Game::new(1280.0, 720.0);
        let start = game.position;
        game.begin(start);
        game.aim(Point::new(start.x + 100.0, start.y + 100.0));
        let mut scene = game.scenery();
        let mut dots = Vec::new();
        game.trajectory(&mut dots);
        scene.extend(dots.into_iter().map(crate::shared::Primitive::Circle));
        scene.push(crate::shared::Primitive::Circle(Dot {
            center: start,
            radius: RADIUS,
            color: 0xffe98a3b,
        }));
        crate::platform::windows::export_scene_preview(&scene);
    }

    #[test]
    fn hiding_discards_in_progress_shot() {
        let mut app = App::new(1000.0, 800.0);
        app.resume(1000.0, 800.0);
        let p = app.game.position;
        app.game.begin(p);
        app.game.aim(Point::new(p.x + 90.0, p.y + 90.0));
        app.game.release();
        app.starting = true;
        app.game.score = 12;
        app.hide();
        assert!(!app.starting);
        assert!(!app.visible);
        assert_eq!(app.game.phase, Phase::Ready);
        app.resume(800.0, 600.0);
        assert_eq!(app.game.phase, Phase::Ready);
        assert_eq!(app.game.score, 12);
    }
}
