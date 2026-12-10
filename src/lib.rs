pub mod engine;

use engine::{Settings, FOV_SCALES};
use mod_api::client::widgets::Button;
use mod_api::{
    ClientHost, ComputeFovModifierEvent, Hooks, InputKeyEvent, KeyAction, ScreenInitPostEvent, Text,
};
use std::sync::{Arc, Mutex};

#[derive(Default)]
pub struct LunaVisuals {
    settings: Arc<Mutex<Settings>>,
}

#[mod_api::sunrise_mod]
impl Hooks for LunaVisuals {
    fn input_key(&self, host: &mut dyn ClientHost, event: &mut InputKeyEvent<'_>) {
        if event.action == KeyAction::Press && event.key == "key.keyboard.f8" && host.playing() {
            host.mod_screen_open(engine::ID);
        }
    }

    fn screen_init_post(&self, host: &dyn ClientHost, event: &mut ScreenInitPostEvent<'_>) {
        if host.mod_screen() != Some(engine::ID) {
            return;
        }
        let label = self.settings.lock().map(|s| engine::fov_label(&s)).unwrap_or_default();
        let state = Arc::clone(&self.settings);
        event.widgets.add_button(Button::new(
            [12.0, 42.0, 190.0, 22.0],
            Text::literal(&label),
            move |_, _host| {
                if let Ok(mut s) = state.lock() {
                    s.fov_index = engine::next(s.fov_index, FOV_SCALES.len());
                }
            },
        ));
    }

    fn compute_fov_modifier(&self, event: &mut ComputeFovModifierEvent) {
        if let Ok(s) = self.settings.lock() {
            event.modifier = engine::fov_modifier(event.base as f32, &s) as _;
        }
    }
}
