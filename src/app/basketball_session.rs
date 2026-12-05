use crate::{
    games::basketball,
    platform::windows::{Platform, decode_image},
    shared::{Dot, Icon, Primitive, settings::Settings},
};
use std::sync::Arc;

/// Basketball-only images and caches live exactly as long as this game session.
pub(super) struct BasketballSession {
    pub game: basketball::Game,
    artwork: Option<(Arc<Icon>, Arc<Icon>)>,
    dots: Vec<Dot>,
    sprite_shot: Option<u64>,
    scene_key: Option<(u32, bool)>,
}
impl BasketballSession {
    pub fn new(w: f32, h: f32) -> Self {
        Self {
            game: basketball::Game::new(w, h),
            artwork: None,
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

        if self.artwork.is_none() {
            self.artwork = Some((
                Arc::new(decode_image(include_bytes!(
                    "../../assets/basketball/basketball.png"
                ))?),
                Arc::new(decode_image(include_bytes!(
                    "../../assets/basketball/hoop.png"
                ))?),
            ));
        }
        let (ball, hoop) = self.artwork.as_ref().unwrap();
        if self.sprite_shot != Some(g.shot_id) {
            let icon = if configuration.basketball || icons.is_empty() {
                ball
            } else {
                &icons[(g.shot_id as usize - 1) % icons.len()]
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
        if configuration.trajectory {
            g.trajectory(&mut self.dots);
        }
        platform.draw(g.position, basketball::RADIUS, &self.dots)?;

        Ok(())
    }
}
