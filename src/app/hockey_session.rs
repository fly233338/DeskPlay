use crate::{
    games::goal_hockey,
    platform::windows::Platform,
    shared::{Icon, language::Language},
};
use std::sync::Arc;
/// Images are uploaded once per appearance/geometry change. The three small native
/// layers move independently; score and help text never share a moving bitmap.
pub(super) struct HockeySession {
    pub game: goal_hockey::Game,
    sprites_ready: bool,
    scene_key: Option<(goal_hockey::SceneKey, Language)>,
}
impl HockeySession {
    pub fn new(w: f32, h: f32) -> Self {
        Self {
            game: goal_hockey::Game::new(w, h),
            sprites_ready: false,
            scene_key: None,
        }
    }
    pub fn invalidate(&mut self) {
        self.sprites_ready = false;
        self.scene_key = None;
    }
    pub fn render(
        &mut self,
        platform: &mut Platform,
        icons: &[Arc<Icon>],
    ) -> windows::core::Result<()> {
        let language = platform.language();
        if !self.sprites_ready {
            platform.set_moving_sprites(&self.game.sprite_shapes(icons))?;
            self.sprites_ready = true;
        }
        let key = (self.game.scene_key(), language);
        if self.scene_key != Some(key) {
            platform.set_scene(&self.game.scenery(icons, language))?;
            self.scene_key = Some(key);
        }
        platform.move_sprites(&self.game.sprite_positions())
    }
}
