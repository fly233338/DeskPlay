use crate::shared::language::Text;
mod basketball_session;
mod hockey_session;
mod settings;
use crate::{
    games::{angry_birds, basketball, blocks, curling, snooker},
    platform::windows::{DesktopVisibility, Event, Platform},
    shared::{
        GameKey, Icon, Point,
        placement::{MovableIcon, Placement},
        settings::{SettingOption, Settings, SettingsPage},
    },
};
use basketball_session::BasketballSession;
use hockey_session::HockeySession;
use std::{sync::Arc, time::Instant};

#[derive(Clone, Copy, PartialEq)]
enum Selection {
    Basketball,
    Snooker,
    Curling,
    Blocks,
    AngryBirds,
    GoalHockey,
}
impl Selection {
    fn uses_keyboard(self) -> bool {
        matches!(self, Self::Blocks | Self::Snooker)
    }
    const ALL: &'static [Self] = &[
        Self::Basketball,
        Self::Snooker,
        Self::Curling,
        Self::Blocks,
        Self::AngryBirds,
        Self::GoalHockey,
    ];
    fn cycle(self, direction: i32) -> Self {
        let index = Self::ALL.iter().position(|&game| game == self).unwrap() as i32;
        Self::ALL[(index + direction).rem_euclid(Self::ALL.len() as i32) as usize]
    }
    fn settings_page(self) -> SettingsPage {
        use SettingOption::*;
        match self {
            Self::Basketball => SettingsPage {
                title: "Basketball",
                help: Some(crate::shared::language::Text::BasketballHelp),
                options: &[BasketballAim],
            },
            Self::Snooker => SettingsPage {
                title: "Snooker",
                help: Some(crate::shared::language::Text::SnookerHelp),
                options: &[SnookerAim, SnookerPenalty],
            },
            Self::Blocks => SettingsPage {
                title: "Stack",
                help: Some(crate::shared::language::Text::StackHelp),
                options: &[],
            },
            Self::AngryBirds => SettingsPage {
                title: "Angry Birds",
                help: Some(crate::shared::language::Text::AngryBirdsHelp),
                options: &[],
            },
            Self::GoalHockey => SettingsPage {
                title: "Hotkey",
                help: Some(crate::shared::language::Text::HockeyHelp),
                options: &[HockeyDifficulty],
            },
            Self::Curling => SettingsPage {
                title: "Curling",
                help: Some(crate::shared::language::Text::CurlingHelp),
                options: &[CurlingSensitivity],
            },
        }
    }
    fn index(self) -> usize {
        Self::ALL.iter().position(|&v| v == self).unwrap()
    }
}

enum Game {
    Basketball(BasketballSession),
    Snooker(snooker::Game),
    Curling(curling::Game),
    Blocks(Box<blocks::Game>),
    AngryBirds(angry_birds::Game),
    GoalHockey(HockeySession),
}
impl Game {
    fn selection(&self) -> Selection {
        match self {
            Self::Basketball(_) => Selection::Basketball,
            Self::Snooker(_) => Selection::Snooker,
            Self::Curling(_) => Selection::Curling,
            Self::Blocks(_) => Selection::Blocks,
            Self::AngryBirds(_) => Selection::AngryBirds,
            Self::GoalHockey(_) => Selection::GoalHockey,
        }
    }

    fn new(selected: Selection, w: f32, h: f32) -> Self {
        match selected {
            Selection::Basketball => Self::Basketball(BasketballSession::new(w, h)),
            Selection::Snooker => Self::Snooker(snooker::Game::new(w, h)),
            Selection::Curling => Self::Curling(curling::Game::new(w, h)),
            Selection::Blocks => Self::Blocks(Box::new(blocks::Game::new(w, h))),
            Selection::AngryBirds => Self::AngryBirds(angry_birds::Game::new(w, h)),
            Selection::GoalHockey => Self::GoalHockey(HockeySession::new(w, h)),
        }
    }
    fn invalidate(&mut self) {
        if let Self::Basketball(session) = self {
            session.invalidate();
        }
        if let Self::GoalHockey(session) = self {
            session.invalidate();
        }
    }
    fn settings_changed(&mut self) {
        if let Self::Basketball(session) = self {
            session.settings_changed();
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
            Self::GoalHockey(g) => g.game.configure(settings.hockey_difficulty),
            Self::Blocks(_) | Self::AngryBirds(_) => {}
        }
    }
    fn needs_tick(&self) -> bool {
        match self {
            Self::Basketball(g) => g.game.phase == basketball::Phase::Flying,
            Self::Snooker(g) => g.needs_tick(),
            Self::Curling(g) => g.moving(),
            Self::Blocks(g) => g.needs_tick(),
            Self::AngryBirds(g) => g.needs_tick(),
            Self::GoalHockey(g) => g.game.needs_tick(),
        }
    }
    fn movable_icons(&self) -> Option<Vec<MovableIcon>> {
        match self {
            Self::Basketball(g) => Some(g.game.movable_icons()),
            Self::Snooker(g) => Some(g.movable_icons()),
            Self::Curling(_) | Self::Blocks(_) | Self::AngryBirds(_) | Self::GoalHockey(_) => None,
        }
    }
    fn place_icon(&mut self, id: usize, p: Point) -> bool {
        match self {
            Self::Basketball(g) => g.game.place_icon(id, p),
            Self::Snooker(g) => g.place_icon(id, p),
            Self::Curling(_) | Self::Blocks(_) | Self::AngryBirds(_) | Self::GoalHockey(_) => false,
        }
    }
    fn restore_icon(&mut self, id: usize, p: Point) {
        match self {
            Self::Basketball(g) => g.game.restore_icon(id, p),
            Self::Snooker(g) => g.restore_icon(id, p),
            Self::Curling(_) | Self::Blocks(_) | Self::AngryBirds(_) | Self::GoalHockey(_) => {}
        }
    }
    fn key(&mut self, key: GameKey, down: bool) {
        match self {
            Self::Blocks(g) => g.key(key, down),
            Self::Snooker(g) => g.key(key, down),
            _ => {}
        }
    }
    fn focus(&mut self, focused: bool) {
        match self {
            Self::Blocks(g) => g.focus(focused),
            Self::Snooker(g) => g.focus(focused),
            _ => {}
        }
    }
    fn wheel(&mut self, delta: i32) -> bool {
        if let Self::Snooker(g) = self {
            g.wheel(delta)
        } else {
            false
        }
    }
    fn begin(&mut self, p: Point) -> bool {
        match self {
            Self::Basketball(g) => g.game.begin(p),
            Self::Snooker(g) => g.begin(p),
            Self::Curling(g) => g.begin(p),
            Self::Blocks(g) => g.begin(p),
            Self::AngryBirds(g) => g.begin(p),
            Self::GoalHockey(g) => g.game.begin(p),
        }
    }
    fn aim(&mut self, p: Point) -> bool {
        match self {
            Self::Basketball(g) => {
                let aiming = g.game.phase == basketball::Phase::Aiming;
                g.game.aim(p);
                aiming
            }
            Self::Snooker(g) => g.aim(p),
            Self::Curling(g) => g.aim(p),
            Self::Blocks(g) => g.aim(p),
            Self::AngryBirds(g) => g.aim(p),
            Self::GoalHockey(g) => g.game.aim(p),
        }
    }
    fn release(&mut self) {
        match self {
            Self::Basketball(g) => g.game.release(),
            Self::Snooker(g) => g.release(),
            Self::Curling(g) => g.release(),
            Self::Blocks(g) => g.release(),
            Self::AngryBirds(g) => g.release(),
            Self::GoalHockey(g) => g.game.release(),
        }
    }
    fn cancel(&mut self) -> bool {
        match self {
            Self::Basketball(g) => g.game.cancel_aim(),
            Self::Snooker(g) => g.cancel(),
            Self::Curling(g) => g.cancel(),
            Self::Blocks(g) => g.cancel(),
            Self::AngryBirds(g) => g.cancel(),
            Self::GoalHockey(g) => g.game.cancel(),
        }
    }
    fn hide(&mut self) {
        match self {
            Self::Basketball(g) => g.game.reset(),
            Self::Snooker(g) => g.hide(),
            Self::Curling(g) => g.hide(),
            Self::Blocks(g) => g.hide(),
            Self::AngryBirds(g) => g.hide(),
            Self::GoalHockey(g) => g.game.hide(),
        }
    }
    fn restart(&mut self) {
        match self {
            Self::Basketball(g) => g.game.restart(),
            Self::Snooker(g) => g.restart(),
            Self::Curling(g) => g.restart(),
            Self::Blocks(g) => g.restart(),
            Self::AngryBirds(g) => g.restart(),
            Self::GoalHockey(g) => g.game.restart(),
        }
    }
    fn update(&mut self, dt: f32) {
        match self {
            Self::Basketball(g) => g.game.update(dt),
            Self::Snooker(g) => g.update(dt),
            Self::Curling(g) => g.update(dt),
            Self::Blocks(g) => g.update(dt),
            Self::AngryBirds(g) => g.update(dt),
            Self::GoalHockey(g) => g.game.update(dt),
        }
    }
    fn resize(&mut self, w: f32, h: f32) {
        match self {
            Self::Basketball(g) => g.game.resize(w, h),
            Self::Snooker(g) => g.resize(w, h),
            Self::Curling(g) => g.resize(w, h),
            Self::Blocks(g) => g.resize(w, h),
            Self::AngryBirds(g) => g.resize(w, h),
            Self::GoalHockey(g) => g.game.resize(w, h),
        }
    }
    fn dimensions(&self) -> (f32, f32) {
        match self {
            Self::Basketball(g) => g.game.dimensions(),
            Self::Snooker(g) => g.dimensions(),
            Self::Curling(g) => g.dimensions(),
            Self::Blocks(g) => g.dimensions(),
            Self::AngryBirds(g) => g.dimensions(),
            Self::GoalHockey(g) => g.game.dimensions(),
        }
    }
}
struct App {
    selection: Selection,
    game: Game,
    active: bool,
    starting: bool,
    suspended: bool,
    paused: bool,
    // Dropped before native platform teardown on every exit path.
    desktop: Option<DesktopVisibility>,
    configuration: Settings,
    icons: Vec<Arc<Icon>>,
    scene_dirty: bool,
    placement: Option<Placement>,
}
impl App {
    fn browse(&mut self, platform: &mut Platform, direction: i32) {
        self.selection = self.selection.cycle(direction);
        platform.settings_page(self.selection.settings_page());
        platform.game_title(self.selection.index(), direction);
        if !self.active && !self.starting {
            platform.status(Text::Ready);
        }
    }

    fn pause_if_external(&mut self, platform: &mut Platform, external: bool) -> bool {
        if external && self.active && !self.suspended && !self.paused {
            self.pause(platform, true);
            true
        } else {
            false
        }
    }
    fn pause(&mut self, platform: &mut Platform, paused: bool) {
        if !self.active {
            return;
        }
        self.paused = paused;
        if paused {
            platform.controls_enabled(false);
        }
        self.cancel_placement();
        self.game.cancel();
        self.game.focus(!paused);
        platform.release_capture();
        self.invalidate();
        platform.status(if paused { Text::Paused } else { Text::Playing });
        if !paused && self.game.selection().uses_keyboard() {
            platform.focus_game();
        }
    }
    fn prepare_selected(&mut self, platform: &mut Platform) -> windows::core::Result<()> {
        self.hide(platform);
        if self.selection != self.game.selection() {
            platform.set_area_inset(if self.selection == Selection::Basketball {
                16.0
            } else {
                0.0
            })?;
            let (w, h) = platform.dimensions();
            self.game = Game::new(self.selection, w, h);
            self.game.configure(self.configuration);
            self.invalidate();
        }
        platform.keyboard_input(self.game.selection().uses_keyboard());
        Ok(())
    }
    fn start_selected(&mut self, platform: &mut Platform) -> windows::core::Result<()> {
        self.prepare_selected(platform)?;
        self.starting = true;
        platform.refresh_icons();
        platform.status(Text::Opening);
        if platform.show_desktop().is_err() {
            self.starting = false;
            platform.finish_start(true);
        }
        Ok(())
    }

    fn cancel_placement(&mut self) -> bool {
        if let Some(drag) = self.placement.take() {
            self.game.restore_icon(drag.id, drag.original);
            true
        } else {
            false
        }
    }
    fn begin_input(&mut self, p: Point, platform: &mut Platform) {
        if self.game.begin(p) {
            platform.capture();
        }
    }
    fn hide(&mut self, platform: &mut Platform) {
        self.cancel_placement();
        self.starting = false;
        self.active = false;
        self.paused = false;
        platform.running_game(None);
        self.game.hide();
        platform.hide();
        self.desktop = None;
    }
    fn invalidate(&mut self) {
        self.game.invalidate();
        self.scene_dirty = true;
    }
    fn render(&mut self, platform: &mut Platform) -> windows::core::Result<()> {
        let language = platform.language();
        match &mut self.game {
            Game::Basketball(session) => {
                session.render(platform, self.configuration, &self.icons)?
            }
            Game::Snooker(g) => {
                if self.scene_dirty | g.take_scene_dirty() {
                    platform.set_scene(&g.scenery(language))?;
                }
                platform.draw_objects(&g.objects(&self.icons, language))?;
            }
            Game::Blocks(g) => {
                if self.scene_dirty {
                    platform.set_scene(&g.scenery(language))?;
                }
                platform.draw_objects(&g.objects(&self.icons, language))?;
            }
            Game::AngryBirds(g) => {
                if self.scene_dirty {
                    platform.set_scene(&g.scenery(language))?;
                }
                platform.draw_objects(&g.objects(&self.icons, language))?;
            }
            Game::GoalHockey(session) => session.render(platform, &self.icons)?,
            Game::Curling(g) => {
                if self.scene_dirty {
                    platform.set_scene(&g.scenery(language))?;
                }
                platform.draw_objects(&g.objects(&self.icons, language))?;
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
        paused: false,
        desktop: None,
        configuration,
        icons: vec![],
        scene_dirty: true,
        placement: None,
    };
    let mut last_tick = Instant::now();
    let mut ticking = false;
    loop {
        let event = platform.next_event()?;
        let mut redraw = false;
        let mut restack = false;
        let external = matches!(event, Event::ExternalFocus) || platform.external_foreground();
        if app.pause_if_external(&mut platform, external) {
            redraw = true;
            restack = true;
        }
        match event {
            Event::ExternalFocus => {}
            Event::AimInput { position, wheel }
                if app.active
                    && !app.suspended
                    && !app.paused
                    && app.placement.is_none()
                    && platform.input_foreground() =>
            {
                if let Some(p) = position {
                    redraw |= app.game.aim(p);
                }
                redraw |= app.game.wheel(wheel);
            }
            Event::Quit => break,
            Event::LanguageChanged => {
                app.invalidate();
                redraw = true;
            }
            Event::SelectGame(direction) => {
                app.browse(&mut platform, direction);
            }
            Event::Play | Event::Toggle if !app.active && !app.starting => {
                app.start_selected(&mut platform)?;
            }
            Event::Play if app.active => {
                if app.selection == app.game.selection() {
                    app.pause(&mut platform, false);
                    platform.show_desktop()?;
                    platform.finish_start(false);
                    restack = true;
                    redraw = true;
                } else {
                    app.start_selected(&mut platform)?;
                }
            }
            Event::PauseToggle if app.active && !app.suspended => {
                app.pause(&mut platform, !app.paused);
                redraw = true;
                restack = true;
            }
            Event::Resume if app.active && !app.suspended => {
                app.pause(&mut platform, false);
                redraw = true;
                restack = true;
            }
            Event::GameSettings if app.active && !app.suspended => {
                app.pause(&mut platform, true);
                platform.game_settings(app.game.selection().settings_page());
                redraw = true;
                restack = true;
            }
            Event::Hide | Event::Toggle => {
                app.hide(&mut platform);
                platform.status(Text::Hidden);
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
            Event::Key(key, down)
                if app.active && !app.suspended && !app.paused && platform.input_foreground() =>
            {
                app.game.key(key, down);
                if down && key == GameKey::Space && app.game.selection() == Selection::Snooker {
                    platform.release_capture();
                }
                app.scene_dirty = true;
                redraw = true;
            }
            Event::GameFocus(focused) if app.active && !app.suspended && !app.paused => {
                app.game.focus(focused);
                if !focused {
                    app.cancel_placement();
                    app.game.cancel();
                    platform.release_capture();
                }
                redraw = true;
            }
            Event::Foreground if app.active && !app.suspended => {
                restack = true;
            }
            Event::Suspend(suspended) => {
                app.suspended = suspended;
                app.starting = false;
                if suspended {
                    app.cancel_placement();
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
                        platform.status(Text::DesktopUnavailable);
                    }
                    app.invalidate();
                    redraw = true;
                    restack = true;
                }
            }
            Event::DesktopChanged => {
                app.hide(&mut platform);
                app.invalidate();
                platform.status(Text::Ready);
            }
            Event::Environment => {
                app.cancel_placement();
                app.game.cancel();
                platform.release_capture();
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
                    app.game.settings_changed();
                    app.invalidate();
                    redraw = true;
                }
            }
            Event::Restart => {
                app.cancel_placement();
                app.game.configure(app.configuration);
                app.game.restart();
                app.pause(&mut platform, false);
                platform.release_capture();
                app.invalidate();
                redraw = true;
            }
            Event::DoubleDown(p) if app.active && !app.suspended && !app.paused => {
                app.cancel_placement();
                app.game.cancel();
                platform.release_capture();
                if let Some(icons) = app.game.movable_icons() {
                    app.placement = Placement::begin(&icons, p);
                    if app.placement.is_some() {
                        platform.capture();
                    }
                } else {
                    app.begin_input(p, &mut platform);
                }
                app.scene_dirty = true;
                redraw = true;
            }
            Event::Down(p) if app.active && !app.suspended && !app.paused => {
                app.cancel_placement();
                app.begin_input(p, &mut platform);
                app.scene_dirty = true;
                redraw = true;
            }
            Event::Move(p) if app.active && !app.suspended && !app.paused => {
                redraw = if let Some(drag) = &app.placement {
                    app.game.place_icon(drag.id, drag.position(p))
                } else if app.game.selection() != Selection::Snooker {
                    app.game.aim(p)
                } else {
                    false
                };
            }
            Event::Up(p) if app.active && !app.suspended && !app.paused => {
                if let Some(drag) = app.placement.take() {
                    app.game.place_icon(drag.id, drag.position(p));
                } else {
                    if app.game.selection() != Selection::Snooker {
                        app.game.aim(p);
                    }
                    app.game.release();
                }
                app.scene_dirty = true;
                platform.release_capture();
                last_tick = Instant::now();
                redraw = true;
            }
            Event::Cancel => {
                if app.cancel_placement() | app.game.cancel() {
                    redraw = true;
                }
                platform.release_capture();
            }
            Event::Tick if app.active && !app.suspended && !app.paused && app.game.needs_tick() => {
                let now = Instant::now();
                app.game.update(now.duration_since(last_tick).as_secs_f32());
                last_tick = now;
                if !app.game.needs_tick() {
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
                        app.paused = false;
                        platform.running_game(Some(app.game.selection().index()));
                        app.invalidate();
                        platform.status(Text::Playing);
                        redraw = true;
                        restack = true;
                    }
                    Err(_) => {
                        platform.finish_start(true);
                        platform.status(Text::DesktopUnavailable);
                    }
                }
            }
        }
        let enabled = app.active && !app.suspended && !app.paused;
        platform.controls_enabled(enabled);
        let snooker =
            matches!(&app.game,Game::Snooker(g) if !g.moving()) && app.placement.is_none();
        if platform.aim_mouse(enabled && snooker).is_err() {
            app.pause(&mut platform, true);
            platform.status(Text::MouseUnavailable);
            redraw = true;
        }
        app.game.configure(app.configuration);
        let next_tick = app.active && !app.suspended && !app.paused && app.game.needs_tick();
        if next_tick && !ticking {
            last_tick = Instant::now();
        }
        platform.animate(next_tick)?;
        ticking = next_tick;
        platform.pause_ui(app.active && !app.suspended, app.paused)?;
        if app.active && !app.suspended {
            if redraw {
                app.render(&mut platform)?;
            }
            if restack {
                platform.restore_layers()?;
                platform.sync_layers();
                if app.game.selection().uses_keyboard()
                    && !app.paused
                    && platform.desktop_is_foreground()
                {
                    platform.focus_game();
                }
            }
        }
    }
    app.hide(&mut platform);
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::language::Language;
    #[test]
    fn browsing_and_pause_preserve_the_running_shot_until_play() {
        let mut platform = Platform::create(false).unwrap();
        let mut app = App {
            selection: Selection::Snooker,
            game: Game::new(Selection::Snooker, 1280.0, 720.0),
            active: true,
            starting: false,
            suspended: false,
            paused: false,
            desktop: None,
            configuration: Settings::default(),
            icons: vec![],
            scene_dirty: true,
            placement: None,
        };
        if let Game::Snooker(g) = &mut app.game {
            let p = g.balls[0].p;
            g.aim(Point::new(p.x + 500.0, p.y));
            g.wheel(2000);
            g.release();
            g.key(GameKey::Space, true);
            g.update(0.05);
        }
        let snapshot = if let Game::Snooker(g) = &app.game {
            (g.balls[0].p, g.balls[0].v, g.score)
        } else {
            unreachable!()
        };
        app.browse(&mut platform, 1);
        app.browse(&mut platform, 1);
        assert!(
            app.active
                && app.selection == Selection::Blocks
                && app.game.selection() == Selection::Snooker
        );
        assert!(!app.pause_if_external(&mut platform, false));
        assert!(app.pause_if_external(&mut platform, true));
        assert!(app.paused && app.game.needs_tick());
        assert!(!app.pause_if_external(&mut platform, false));
        assert!(app.paused);
        app.pause(&mut platform, false);
        if let Game::Snooker(g) = &app.game {
            assert_eq!((g.balls[0].p, g.balls[0].v, g.score), snapshot);
        }
        app.prepare_selected(&mut platform).unwrap();
        assert!(app.game.selection() == Selection::Blocks && !app.active && !app.paused);
    }
    #[test]
    fn switching_and_interrupted_shot() {
        for (i, &game) in Selection::ALL.iter().enumerate() {
            assert!(game.cycle(1) == Selection::ALL[(i + 1) % Selection::ALL.len()]);
            assert!(game.cycle(1).cycle(-1) == game);
        }
        let selected = Selection::Basketball.cycle(1);
        assert!(selected == Selection::Snooker);
        let mut g = Game::new(selected, 1280., 720.);
        if let Game::Snooker(s) = &mut g {
            let p = s.balls[0].p;
            s.aim(Point::new(p.x + 500.0, p.y));
            s.wheel(1200);
            s.release();
            s.key(GameKey::Space, true);
        }
        assert!(g.needs_tick());
        g.hide();
        assert!(!g.needs_tick());
        assert_eq!(g.dimensions(), (1280., 720.));
    }
    #[test]
    fn restart_resets_each_selected_game() {
        for &selected in Selection::ALL {
            let mut game = Game::new(selected, 1280.0, 720.0);
            match &mut game {
                Game::Basketball(s) => {
                    s.game.score = 12;
                    let p = s.game.position;
                    assert!(s.game.begin(p));
                    s.game.aim(Point::new(p.x + 60.0, p.y + 60.0));
                    s.game.release();
                }
                Game::Snooker(s) => {
                    s.score = 12;
                    let p = s.balls[0].p;
                    s.aim(Point::new(p.x + 500.0, p.y));
                    s.wheel(1200);
                    s.release();
                    s.key(GameKey::Space, true);
                }
                Game::Blocks(s) => s.score = 12,
                Game::AngryBirds(s) => s.score = 12,
                Game::GoalHockey(s) => s.game.scores = [2, 3],
                Game::Curling(s) => {
                    s.thrown = 4;
                    s.score = 12;
                }
            }
            game.restart();
            game.invalidate();
            assert_eq!(game.needs_tick(), matches!(game, Game::Blocks(_)));
            match &game {
                Game::Basketball(s) => assert_eq!(s.game.score, 0),
                Game::Snooker(s) => {
                    assert_eq!(s.score, 0);
                    assert_eq!(s.balls.iter().filter(|b| b.live).count(), 22);
                }
                Game::Blocks(s) => assert_eq!(s.score, 0),
                Game::AngryBirds(s) => assert_eq!(s.score, 0),
                Game::GoalHockey(s) => assert_eq!(s.game.scores, [0, 0]),
                Game::Curling(s) => {
                    assert_eq!(s.score, 0);
                    assert_eq!(s.thrown, 0);
                    assert_eq!(s.balls.len(), 1);
                }
            }
        }
    }
    #[test]
    fn shared_placement_can_commit_cancel_and_opt_out() {
        for selected in [Selection::Basketball, Selection::Snooker] {
            let mut game = Game::new(selected, 1280.0, 720.0);
            let icons = game.movable_icons().unwrap();
            let icon = icons[0];
            let drag =
                Placement::begin(&icons, Point::new(icon.center.x + 5.0, icon.center.y + 3.0))
                    .unwrap();
            let target = drag.position(Point::new(605.0, 603.0));
            assert!(game.place_icon(drag.id, target));
            assert_eq!(
                game.movable_icons()
                    .unwrap()
                    .iter()
                    .find(|i| i.id == drag.id)
                    .unwrap()
                    .center,
                target
            );
            game.restore_icon(drag.id, drag.original);
            assert_eq!(
                game.movable_icons()
                    .unwrap()
                    .iter()
                    .find(|i| i.id == drag.id)
                    .unwrap()
                    .center,
                icon.center
            );
            assert!(game.place_icon(drag.id, target));
            if matches!(game, Game::Snooker(_)) {
                game.aim(Point::new(target.x + 300.0, target.y));
                game.wheel(1200);
            } else {
                assert!(game.begin(target));
                game.aim(Point::new(target.x - 80.0, target.y));
            }
            game.release();
            if matches!(game, Game::Snooker(_)) {
                game.key(GameKey::Space, true);
            }
            assert!(game.needs_tick());
            assert!(game.movable_icons().unwrap().is_empty());
        }
        let game = Game::new(Selection::Curling, 1280.0, 720.0);
        assert!(game.movable_icons().is_none());
    }
    #[test]
    fn new_game_hide_resize_and_settings() {
        for selected in [
            Selection::Blocks,
            Selection::AngryBirds,
            Selection::GoalHockey,
        ] {
            let mut game = Game::new(selected, 1280.0, 720.0);
            game.configure(Settings::default());
            game.hide();
            game.resize(1280.0, 720.0);
            assert!(!game.needs_tick());
            game.resize(1920.0, 1080.0);
            assert_eq!(game.dimensions(), (1920.0, 1080.0));
            game.hide();
            assert!(!game.needs_tick());
        }
    }
    #[test]
    fn export_localized_game_previews() {
        for language in [Language::Chinese, Language::English] {
            crate::platform::windows::preview_language(language);
            for selected in Selection::ALL {
                let game = Game::new(*selected, 1280.0, 720.0);
                let (mut scene, objects) = match game {
                    Game::Basketball(g) => (g.game.icon_scenery(&[]), vec![]),
                    Game::Snooker(g) => (g.scenery(language), g.objects(&[], language)),
                    Game::Curling(g) => (g.scenery(language), g.objects(&[], language)),
                    Game::Blocks(g) => (g.scenery(language), g.objects(&[], language)),
                    Game::AngryBirds(g) => (g.scenery(language), g.objects(&[], language)),
                    Game::GoalHockey(g) => {
                        (g.game.scenery(&[], language), g.game.objects(&[], language))
                    }
                };
                scene.extend(objects);
                crate::platform::windows::export_scene_preview(&scene, &[]);
                std::fs::copy(
                    "target/game-preview.bmp",
                    format!(
                        "target/game-{}-{}.bmp",
                        if language == Language::Chinese {
                            "zh"
                        } else {
                            "en"
                        },
                        selected.index()
                    ),
                )
                .unwrap();
            }
        }
    }
}
