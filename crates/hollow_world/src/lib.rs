use bevy::prelude::*;
use hollow_core::HollowSet;
use serde::{Deserialize, Serialize};

/// Distinguishes seamless immersive interiors from instanced Dungeon buildings.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BuildingKind {
    ImmersiveInterior,
    DungeonInstance,
}

/// Plugin registering single-city chunk streaming, seamless interiors, and Dungeon gates.
pub struct HollowWorldPlugin;

impl Plugin for HollowWorldPlugin {
    fn build(&self, app: &mut App) {
        app.configure_sets(FixedUpdate, HollowSet::Simulation);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hollow_core::testing::headless_app;

    #[test]
    fn world_plugin_registers_in_headless_app() {
        let mut app = headless_app();
        app.add_plugins(HollowWorldPlugin);
        app.world_mut().spawn(BuildingKind::ImmersiveInterior);
        app.world_mut().spawn(BuildingKind::DungeonInstance);
        app.update();
    }
}
