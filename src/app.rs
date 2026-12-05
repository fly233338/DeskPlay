mod settings;
use crate::shared::settings::Settings;
use crate::{
    games::icon_hoop::{Game, Phase, RADIUS},
    shared::{Dot, Icon, Point},
};
use std::sync::Arc;

pub struct App {
    pub active: bool,
    starting: bool,
    suspended: bool,
    configuration: Settings,
    ball_image: Option<Icon>,
    hoop_image: Option<Arc<Icon>>,
    object_dirty: bool,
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
            active: false,
            starting: false,
            suspended: false,
            configuration: Settings::default(),
            ball_image: None,
            hoop_image: None,
            object_dirty: true,
            game: Game::new(width, height),
            icons: Vec::new(),
            dots: Vec::with_capacity(120),
            pending_icons: None,
            sprite_shot: None,
            scene_key: None,
        }
    }
    pub fn hide(&mut self) {
        self.active = false;
        self.starting = false;
        self.game.reset();
    }
    pub fn resume(&mut self, width: f32, height: f32) {
        self.game.resize(width, height);
        self.scene_key = None;
        self.sprite_shot = None;
        self.active = true;
        self.starting = false;
    }
    pub fn frame(&mut self) -> (Point, f32) {
        if self.configuration.trajectory {
            self.game.trajectory(&mut self.dots);
        } else {
            self.dots.clear();
        }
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
        if self.object_dirty && self.game.phase == Phase::Ready {
            self.sprite_shot = None;
            self.object_dirty = false;
        }
        if self.sprite_shot != Some(self.game.shot_id) {
            let icon = if self.configuration.basketball || self.icons.is_empty() {
                self.ball_image.as_ref()
            } else {
                self.icons
                    .get((self.game.shot_id - 1) as usize % self.icons.len())
            };
            platform.set_icon(icon);
            self.sprite_shot = Some(self.game.shot_id);
        }
        let key = (self.game.score, self.game.feedback());
        if self.scene_key != Some(key) {
            let mut scene = self.game.scenery();
            if let Some(image) = &self.hoop_image {
                let (at, size) = self.game.sprite_bounds();
                scene.insert(
                    0,
                    crate::shared::Primitive::Image {
                        at,
                        size,
                        image: image.clone(),
                    },
                );
            }
            platform.set_scene(&scene)?;
            self.scene_key = Some(key);
        }
        let (position, radius) = self.frame();
        platform.draw(position, radius, &self.dots)
    }
}

pub fn run() -> windows::core::Result<()> {
    use crate::platform::windows::{Event, Platform, decode_image};
    use std::time::Instant;
    let configuration = settings::load();
    let mut platform = Platform::new(configuration)?;
    let (width, height) = platform.dimensions();
    let mut app = App::new(width, height);
    app.configuration = configuration;
    app.ball_image = Some(decode_image(include_bytes!(
        "../assets/icon_hoop/basketball.png"
    ))?);
    app.hoop_image = Some(Arc::new(decode_image(include_bytes!(
        "../assets/icon_hoop/hoop.png"
    ))?));
    let mut last_tick = Instant::now();
    loop {
        let mut restack = false;
        match platform.next_event()? {
            Event::Quit => break,
            Event::Play | Event::Toggle if !app.active && !app.starting => {
                app.hide();
                platform.hide();
                app.starting = true;
                platform.status("Opening…");
                if platform.show_desktop().is_err() {
                    app.starting = false;
                    platform.finish_start(true);
                }
            }
            Event::Play if app.active => {
                platform.show_desktop()?;
                platform.finish_start(false);
                restack = true;
            }
            Event::StartExpired if app.starting => {
                app.starting = false;
                platform.finish_start(true);
            }
            Event::Foreground if app.starting => {}
            Event::Hide | Event::Toggle => {
                app.hide();
                platform.hide();
                platform.status("Hidden");
            }
            Event::Foreground if app.active && !app.suspended => {
                if !platform.desktop_available() && app.game.cancel_aim() {
                    platform.release_capture();
                }
                restack = true;
            }
            Event::Suspend(suspended) => {
                app.suspended = suspended;
                app.starting = false;
                if suspended {
                    platform.hide();
                } else if app.active {
                    platform.refresh_geometry()?;
                    let size = platform.dimensions();
                    if app.game.dimensions() != size {
                        app.game.resize(size.0, size.1);
                    }
                    app.scene_key = None;
                    app.sprite_shot = None;
                    last_tick = Instant::now();
                    platform.animate(app.game.phase == Phase::Flying)?;
                    restack = true;
                }
            }
            Event::Environment => {
                platform.refresh_geometry()?;
                if app.active {
                    let size = platform.dimensions();
                    if app.game.dimensions() != size {
                        platform.release_capture();
                        platform.animate(false)?;
                        app.game.resize(size.0, size.1);
                    }
                    app.scene_key = None;
                    app.sprite_shot = None;
                    restack = true;
                }
            }
            Event::SaveSettings(candidate) => {
                if platform.save_settings(candidate, || settings::save(candidate)) {
                    if app.configuration.basketball != candidate.basketball {
                        app.object_dirty = true;
                    }
                    app.configuration = candidate;
                    restack = true;
                }
            }
            Event::Restart if app.active => {
                app.game.restart();
                platform.release_capture();
                platform.animate(false)?;
            }
            Event::Down(point) if app.active && !app.suspended => {
                if app.game.begin(point) {
                    platform.capture();
                }
            }
            Event::Move(point) if app.active && app.game.phase == Phase::Aiming => {
                app.game.aim(point)
            }
            Event::Up(point) if app.active && app.game.phase == Phase::Aiming => {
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
            Event::Tick if app.active && !app.suspended && app.game.phase == Phase::Flying => {
                let now = Instant::now();
                app.game.update(now.duration_since(last_tick).as_secs_f32());
                last_tick = now;
                platform.animate(app.game.phase == Phase::Flying)?;
            }
            Event::Icons(icons) => app.pending_icons = Some(icons),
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
                restack = true;
            }
        }
        if app.active && !app.suspended {
            app.render(&mut platform)?;
            if restack {
                platform.sync_layers();
            }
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
        let (at, size) = game.sprite_bounds();
        scene.insert(
            0,
            crate::shared::Primitive::Image {
                at,
                size,
                image: Arc::new(
                    crate::platform::windows::decode_image(include_bytes!(
                        "../assets/icon_hoop/hoop.png"
                    ))
                    .unwrap(),
                ),
            },
        );
        let mut dots = Vec::new();
        game.trajectory(&mut dots);
        scene.push(crate::shared::Primitive::Image {
            at: Point::new(start.x - RADIUS, start.y - RADIUS),
            size: Point::new(2.0 * RADIUS, 2.0 * RADIUS),
            image: Arc::new(
                crate::platform::windows::decode_image(include_bytes!(
                    "../assets/icon_hoop/basketball.png"
                ))
                .unwrap(),
            ),
        });
        crate::platform::windows::export_scene_preview(&scene, &dots);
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
        assert!(!app.active);
        assert_eq!(app.game.phase, Phase::Ready);
        app.resume(800.0, 600.0);
        assert_eq!(app.game.phase, Phase::Ready);
        assert_eq!(app.game.score, 12);
    }
}
