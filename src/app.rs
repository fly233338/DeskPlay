mod settings;
use crate::{
    games::{basketball, curling, snooker},
    platform::windows::{DesktopVisibility, Event, Platform, decode_image},
    shared::{
        Dot, Icon, Point, Primitive,
        settings::{SettingOption, Settings, SettingsPage},
    },
};
use std::{sync::Arc, time::Instant};

#[derive(Clone, Copy, PartialEq)]
enum Selection {
    Basketball,
    Snooker,
    Curling,
}
impl Selection {
    fn cycle(self, direction: i32) -> Self {
        let index = match self {
            Self::Basketball => 0,
            Self::Snooker => 1,
            Self::Curling => 2,
        };
        match (index + direction).rem_euclid(3) {
            0 => Self::Basketball,
            1 => Self::Snooker,
            _ => Self::Curling,
        }
    }
    fn settings_page(self) -> SettingsPage {
        use SettingOption::*;
        match self {
            Self::Basketball => SettingsPage {
                title: "Basketball",
                options: &[BasketballObject, BasketballAim],
            },
            Self::Snooker => SettingsPage {
                title: "Snooker",
                options: &[SnookerAim, SnookerPenalty],
            },
            Self::Curling => SettingsPage {
                title: "Curling",
                options: &[CurlingSensitivity],
            },
        }
    }
    fn title(self) -> (&'static str, &'static str) {
        match self {
            Self::Basketball => ("Basketball", "Take a shot."),
            Self::Snooker => ("Snooker", "Make your break."),
            Self::Curling => ("Curling", "Slide. Sweep. Settle."),
        }
    }
}
enum Game {
    Basketball(basketball::Game),
    Snooker(snooker::Game),
    Curling(curling::Game),
}
impl Game {
    fn new(selected: Selection, w: f32, h: f32) -> Self {
        match selected {
            Selection::Basketball => Self::Basketball(basketball::Game::new(w, h)),
            Selection::Snooker => Self::Snooker(snooker::Game::new(w, h)),
            Selection::Curling => Self::Curling(curling::Game::new(w, h)),
        }
    }
    fn configure(&mut self, settings: Settings) {
        match self {
            Self::Basketball(_) => {}
            Self::Snooker(g) => {
                g.aim_line = settings.snooker_trajectory;
                g.foul_penalty = settings.snooker_penalty;
            }
            Self::Curling(g) => g.low_sensitivity = settings.curling_low,
        }
    }
    fn moving(&self) -> bool {
        match self {
            Self::Basketball(g) => g.phase == basketball::Phase::Flying,
            Self::Snooker(g) => g.moving(),
            Self::Curling(g) => g.moving(),
        }
    }
    fn begin(&mut self, p: Point) -> bool {
        match self {
            Self::Basketball(g) => g.begin(p),
            Self::Snooker(g) => g.begin(p),
            Self::Curling(g) => g.begin(p),
        }
    }
    fn aim(&mut self, p: Point) -> bool {
        match self {
            Self::Basketball(g) => {
                let aiming = g.phase == basketball::Phase::Aiming;
                g.aim(p);
                aiming
            }
            Self::Snooker(g) => g.aim(p),
            Self::Curling(g) => g.aim(p),
        }
    }
    fn release(&mut self) {
        match self {
            Self::Basketball(g) => g.release(),
            Self::Snooker(g) => g.release(),
            Self::Curling(g) => g.release(),
        }
    }
    fn cancel(&mut self) -> bool {
        match self {
            Self::Basketball(g) => g.cancel_aim(),
            Self::Snooker(g) => g.cancel(),
            Self::Curling(g) => g.cancel(),
        }
    }
    fn hide(&mut self) {
        match self {
            Self::Basketball(g) => g.reset(),
            Self::Snooker(g) => g.hide(),
            Self::Curling(g) => g.hide(),
        }
    }
    fn restart(&mut self) {
        match self {
            Self::Basketball(g) => g.restart(),
            Self::Snooker(g) => g.restart(),
            Self::Curling(g) => g.restart(),
        }
    }
    fn update(&mut self, dt: f32) {
        match self {
            Self::Basketball(g) => g.update(dt),
            Self::Snooker(g) => g.update(dt),
            Self::Curling(g) => g.update(dt),
        }
    }
    fn resize(&mut self, w: f32, h: f32) {
        match self {
            Self::Basketball(g) => g.resize(w, h),
            Self::Snooker(g) => g.resize(w, h),
            Self::Curling(g) => g.resize(w, h),
        }
    }
    fn dimensions(&self) -> (f32, f32) {
        match self {
            Self::Basketball(g) => g.dimensions(),
            Self::Snooker(g) => g.dimensions(),
            Self::Curling(g) => g.dimensions(),
        }
    }
}
struct App {
    selection: Selection,
    game: Game,
    active: bool,
    starting: bool,
    suspended: bool,
    // Dropped before native platform teardown on every exit path.
    desktop: Option<DesktopVisibility>,
    configuration: Settings,
    icons: Vec<Arc<Icon>>,
    artwork: Option<(Arc<Icon>, Arc<Icon>)>,
    dots: Vec<Dot>,
    sprite_shot: Option<u64>,
    scene_key: Option<(u32, bool)>,
    scene_dirty: bool,
}
impl App {
    fn hide(&mut self, platform: &mut Platform) {
        self.starting = false;
        self.active = false;
        self.game.hide();
        platform.hide();
        self.desktop = None;
    }
    fn invalidate(&mut self) {
        self.sprite_shot = None;
        self.scene_key = None;
        self.scene_dirty = true;
    }
    fn render(&mut self, platform: &mut Platform) -> windows::core::Result<()> {
        match &mut self.game {
            Game::Basketball(g) => {
                if self.artwork.is_none() {
                    self.artwork = Some((
                        Arc::new(decode_image(include_bytes!(
                            "../assets/basketball/basketball.png"
                        ))?),
                        Arc::new(decode_image(include_bytes!(
                            "../assets/basketball/hoop.png"
                        ))?),
                    ));
                }
                let (ball, hoop) = self.artwork.as_ref().unwrap();
                if self.sprite_shot != Some(g.shot_id) {
                    let icon = if self.configuration.basketball || self.icons.is_empty() {
                        ball
                    } else {
                        &self.icons[(g.shot_id as usize - 1) % self.icons.len()]
                    };
                    platform.set_icon(Some(icon));
                    self.sprite_shot = Some(g.shot_id);
                }
                let key = (g.score, g.feedback());
                if self.scene_key != Some(key) {
                    let mut scene = g.scenery();
                    let (at, size) = g.sprite_bounds();
                    scene.insert(
                        0,
                        Primitive::Image {
                            at,
                            size,
                            image: hoop.clone(),
                        },
                    );
                    platform.set_scene(&scene)?;
                    self.scene_key = Some(key);
                }
                self.dots.clear();
                if self.configuration.trajectory {
                    g.trajectory(&mut self.dots);
                }
                platform.draw(g.position, basketball::RADIUS, &self.dots)?;
            }
            Game::Snooker(g) => {
                if self.scene_dirty {
                    platform.set_scene(&g.scenery())?;
                }
                platform.draw_objects(&g.objects(&self.icons))?;
            }
            Game::Curling(g) => {
                if self.scene_dirty {
                    platform.set_scene(&g.scenery())?;
                }
                platform.draw_objects(&g.objects(&self.icons))?;
            }
        }
        self.scene_dirty = false;
        Ok(())
    }
}
pub fn run() -> windows::core::Result<()> {
    let Some(_instance) = crate::platform::windows::Instance::acquire()? else {
        return Ok(());
    };
    DesktopVisibility::recover()?;
    let configuration = settings::load();
    let mut platform = Platform::new(configuration)?;
    platform.settings_page(Selection::Basketball.settings_page());
    let (w, h) = platform.dimensions();
    let mut app = App {
        selection: Selection::Basketball,
        game: Game::new(Selection::Basketball, w, h),
        active: false,
        starting: false,
        suspended: false,
        desktop: None,
        configuration,
        icons: vec![],
        artwork: None,
        dots: vec![],
        sprite_shot: None,
        scene_key: None,
        scene_dirty: true,
    };
    let mut last_tick = Instant::now();
    loop {
        let event = platform.next_event()?;
        let mut redraw = false;
        let mut restack = false;
        match event {
            Event::Quit => break,
            Event::SelectGame(direction) => {
                app.hide(&mut platform);
                app.selection = app.selection.cycle(direction);
                app.artwork = None;
                platform.settings_page(app.selection.settings_page());
                platform.set_area_inset(if app.selection == Selection::Basketball {
                    16.0
                } else {
                    0.0
                })?;
                let (w, h) = platform.dimensions();
                app.game = Game::new(app.selection, w, h);
                app.invalidate();
                let (name, hint) = app.selection.title();
                platform.game_title(name, hint);
                platform.status("Ready");
            }
            Event::Play | Event::Toggle if !app.active && !app.starting => {
                app.hide(&mut platform);
                app.starting = true;
                platform.refresh_icons();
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
            Event::Hide | Event::Toggle => {
                app.hide(&mut platform);
                platform.status("Hidden");
            }
            Event::StartExpired if app.starting => {
                app.starting = false;
                platform.finish_start(true);
            }
            Event::Icons(icons) => {
                app.icons = icons.into_iter().map(Arc::new).collect();
                app.invalidate();
                redraw = true;
            }
            Event::Foreground if app.active && !app.suspended => {
                if !platform.desktop_available() {
                    app.game.cancel();
                    platform.release_capture();
                    redraw = true;
                }
                restack = true;
            }
            Event::Suspend(suspended) => {
                app.suspended = suspended;
                app.starting = false;
                if suspended {
                    app.game.hide();
                    platform.hide();
                    app.desktop = None;
                } else if app.active {
                    platform.refresh_geometry()?;
                    let (w, h) = platform.dimensions();
                    app.game.resize(w, h);
                    if let Ok(guard) = DesktopVisibility::acquire() {
                        app.desktop = Some(guard);
                    } else {
                        app.active = false;
                        platform.status("Desktop unavailable");
                    }
                    app.invalidate();
                    redraw = true;
                    restack = true;
                }
            }
            Event::DesktopChanged => {
                app.hide(&mut platform);
                app.invalidate();
                platform.status("Ready");
            }
            Event::Environment => {
                platform.refresh_geometry()?;
                let (w, h) = platform.dimensions();
                if app.game.dimensions() != (w, h) {
                    platform.release_capture();
                    app.game.hide();
                    app.game.resize(w, h);
                }
                app.invalidate();
                redraw = true;
                restack = true;
            }
            Event::SaveSettings(candidate) => {
                if platform.save_settings(candidate, || settings::save(candidate)) {
                    app.configuration = candidate;
                    if !app.game.moving() {
                        app.sprite_shot = None;
                    }
                    redraw = true;
                }
            }
            Event::Restart if app.active => {
                app.game.restart();
                platform.release_capture();
                app.invalidate();
                redraw = true;
            }
            Event::Down(p) if app.active && !app.suspended => {
                if app.game.begin(p) {
                    platform.capture();
                }
                app.scene_dirty = true;
                redraw = true;
            }
            Event::Move(p) if app.active && !app.suspended => {
                redraw = app.game.aim(p);
            }
            Event::Up(p) if app.active && !app.suspended => {
                app.game.aim(p);
                app.game.release();
                app.scene_dirty = true;
                platform.release_capture();
                last_tick = Instant::now();
                redraw = true;
            }
            Event::Cancel => {
                if app.game.cancel() {
                    redraw = true;
                }
                platform.release_capture();
            }
            Event::Tick if app.active && !app.suspended && app.game.moving() => {
                let now = Instant::now();
                app.game.update(now.duration_since(last_tick).as_secs_f32());
                last_tick = now;
                if !app.game.moving() {
                    platform.release_capture();
                    app.scene_dirty = true;
                }
                redraw = true;
            }
            _ => {}
        }
        if app.starting && !platform.icons_pending() && platform.desktop_is_foreground() {
            app.starting = false;
            platform.finish_start(false);
            if platform.prepare_game()? {
                match DesktopVisibility::acquire() {
                    Ok(guard) => {
                        app.desktop = Some(guard);
                        let (w, h) = platform.dimensions();
                        app.game.resize(w, h);
                        app.active = true;
                        app.suspended = false;
                        app.invalidate();
                        platform.status("Playing");
                        redraw = true;
                        restack = true;
                    }
                    Err(_) => {
                        platform.finish_start(true);
                        platform.status("Desktop unavailable");
                    }
                }
            }
        }
        app.game.configure(app.configuration);
        platform.animate(app.active && !app.suspended && app.game.moving())?;
        if app.active && !app.suspended {
            if redraw {
                app.render(&mut platform)?;
            }
            if restack {
                platform.restore_layers()?;
                platform.sync_layers();
            }
        }
    }
    app.hide(&mut platform);
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn switching_and_interrupted_shot() {
        let selected = Selection::Basketball.cycle(1);
        assert!(selected == Selection::Snooker);
        let mut g = Game::new(selected, 1280., 720.);
        if let Game::Snooker(s) = &mut g {
            let p = s.balls[0].p;
            assert!(s.begin(p));
            s.aim(Point::new(p.x - 80., p.y));
            s.release();
        }
        assert!(g.moving());
        g.hide();
        assert!(!g.moving());
        assert_eq!(g.dimensions(), (1280., 720.));
    }
    #[test]
    fn export_snooker_preview() {
        let game = snooker::Game::new(1280., 720.);
        let mut scene = game.scenery();
        scene.extend(game.objects(&[]));
        crate::platform::windows::export_scene_preview(&scene, &[]);
        std::fs::copy("target/game-preview.bmp", "target/snooker-preview.bmp").unwrap();
        let game = curling::Game::new(1280., 720.);
        let mut scene = game.scenery();
        scene.extend(game.objects(&[]));
        crate::platform::windows::export_scene_preview(&scene, &[]);
        std::fs::copy("target/game-preview.bmp", "target/curling-preview.bmp").unwrap();
    }
}
