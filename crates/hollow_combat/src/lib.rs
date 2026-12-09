use bevy::prelude::*;
use hollow_core::HollowSet;

/// Active weapon fire mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FireMode {
    #[default]
    Auto,
    Burst,
    Semi,
}

/// Plugin registering over-the-shoulder gunplay, melee combos, recoil, and damage resolution.
pub struct HollowCombatPlugin;

impl Plugin for HollowCombatPlugin {
    fn build(&self, app: &mut App) {
        app.configure_sets(FixedUpdate, HollowSet::Combat);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hollow_core::testing::headless_app;

    #[test]
    fn combat_plugin_registers_in_headless_app() {
        let mut app = headless_app();
        app.add_plugins(HollowCombatPlugin);
        app.update();
        assert_eq!(FireMode::default(), FireMode::Auto);
    }
}
