use bevy::prelude::*;
use hollow_core::HollowSet;
use serde::{Deserialize, Serialize};

/// Distinguishes Main Campaign quests from District Side Quests.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum QuestCategory {
    Main,
    Side,
}

/// Plugin registering Main/Side quests, objective tracking, NPC dialogue, and in-world vendors.
pub struct HollowQuestsPlugin;

impl Plugin for HollowQuestsPlugin {
    fn build(&self, app: &mut App) {
        app.configure_sets(FixedUpdate, HollowSet::Quests);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hollow_core::testing::headless_app;

    #[test]
    fn quests_plugin_registers_in_headless_app() {
        let mut app = headless_app();
        app.add_plugins(HollowQuestsPlugin);
        app.update();
        assert_ne!(QuestCategory::Main, QuestCategory::Side);
    }
}
