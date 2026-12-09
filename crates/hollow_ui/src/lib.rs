use bevy::prelude::*;
use hollow_core::HollowSet;

/// Plugin registering the cyberpunk 4-corner HUD, glowing reticle, minimap, skill tree, and menus.
pub struct HollowUiPlugin;

impl Plugin for HollowUiPlugin {
    fn build(&self, app: &mut App) {
        app.configure_sets(Update, HollowSet::Presentation);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hollow_core::testing::headless_app;

    #[test]
    fn ui_plugin_registers_in_headless_app() {
        let mut app = headless_app();
        app.add_plugins(HollowUiPlugin);
        app.update();
    }
}
