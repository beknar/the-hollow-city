use bevy::prelude::*;
use hollow_core::HollowSet;

/// Tactical squad orders issued by Boss entities to subordinate minions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SquadOrder {
    #[default]
    HoldPosition,
    FocusFire,
    FlankPlayer,
    ShieldWall,
    CallReinforcements,
}

/// Plugin registering enemy AI, dynamic NavMesh updates, and Boss squad-command coordination.
pub struct HollowAiPlugin;

impl Plugin for HollowAiPlugin {
    fn build(&self, app: &mut App) {
        app.configure_sets(FixedUpdate, HollowSet::Ai);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hollow_core::testing::headless_app;

    #[test]
    fn ai_plugin_registers_in_headless_app() {
        let mut app = headless_app();
        app.add_plugins(HollowAiPlugin);
        app.update();
        assert_eq!(SquadOrder::default(), SquadOrder::HoldPosition);
    }
}
