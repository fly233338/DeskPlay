use crate::{
    games::basketball,
    platform::windows::Platform,
    shared::{Dot, Icon, settings::Settings},
};
use std::sync::Arc;

/// Basketball-only buffers and caches live exactly as long as this game session.
pub(super) struct BasketballSession {
    pub game: basketball::Game,
    dots: Vec<Dot>,
    sprite_shot: Option<u64>,
    scene_key: Option<(u64, u32, bool)>,
}
impl BasketballSession {
    pub fn new(w: f32, h: f32) -> Self {
        Self {
            game: basketball::Game::new(w, h),
            dots: vec![],
            sprite_shot: None,
            scene_key: None,
        }
    }
    pub fn invalidate(&mut self) {
        self.sprite_shot = None;
        self.scene_key = None;
    }
    pub fn settings_changed(&mut self) {
        if self.game.phase != basketball::Phase::Flying {
            self.sprite_shot = None;
        }
    }
    pub fn render(
        &mut self,
        platform: &mut Platform,
        configuration: Settings,
        icons: &[Arc<Icon>],
    ) -> windows::core::Result<()> {
        let g = &self.game;

        if self.sprite_shot != Some(g.shot_id) {
            let icon = icons.get((g.shot_id as usize - 1) % icons.len().max(1));
            platform.set_icon(icon.map(Arc::as_ref));
            self.sprite_shot = Some(g.shot_id);
        }
        let key = (g.shot_id, g.score, g.feedback());
        if self.scene_key != Some(key) {
            let scene = g.icon_scenery(icons);
            platform.set_scene(&scene)?;
            self.scene_key = Some(key);
        }
        self.dots.clear();
        if configuration.trajectory {
            g.trajectory(&mut self.dots);
        }
        platform.draw(g.position, basketball::RADIUS, &self.dots)?;

        Ok(())
    }
}
