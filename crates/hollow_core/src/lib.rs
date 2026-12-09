use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// High-level application lifecycle states for The Hollow City.
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum GameState {
    #[default]
    Boot,
    MainMenu,
    Loading,
    InGame,
    DungeonTransition,
    Paused,
}

/// Ordered simulation and presentation system sets shared across all workspace crates.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HollowSet {
    Input,
    Simulation,
    Combat,
    Destruction,
    Ai,
    Quests,
    Presentation,
}

/// Platform quality tiers controlling debris caps, shadow cascades, and rain density.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum QualityTier {
    High,
    Medium,
    Low,
}

#[allow(clippy::derivable_impls)]
impl Default for QualityTier {
    fn default() -> Self {
        #[cfg(target_arch = "wasm32")]
        {
            Self::Medium
        }
        #[cfg(target_os = "android")]
        {
            Self::Low
        }
        #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
        {
            Self::High
        }
    }
}

impl QualityTier {
    /// Maximum number of active physics debris chunks allowed in the ring buffer.
    #[must_use]
    pub const fn max_debris_chunks(self) -> usize {
        match self {
            Self::High => 120,
            Self::Medium => 60,
            Self::Low => 40,
        }
    }
}

/// The five playable character classes in The Hollow City.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CharacterClass {
    Soldier,
    Medic,
    Mage,
    Mechanic,
    MartialArtist,
}

impl CharacterClass {
    pub const ALL: [Self; 5] = [
        Self::Soldier,
        Self::Medic,
        Self::Mage,
        Self::Mechanic,
        Self::MartialArtist,
    ];
}

/// Core plugin registering shared states, resources, and ordered `HollowSet` schedules.
pub struct HollowCorePlugin;

impl Plugin for HollowCorePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<GameState>()
            .init_resource::<QualityTier>()
            .configure_sets(
                FixedUpdate,
                (
                    HollowSet::Input,
                    HollowSet::Simulation,
                    HollowSet::Combat,
                    HollowSet::Destruction,
                    HollowSet::Ai,
                    HollowSet::Quests,
                )
                    .chain(),
            )
            .configure_sets(Update, HollowSet::Presentation);
    }
}

/// Helpers for deterministic headless ECS integration tests.
pub mod testing {
    use bevy::prelude::*;
    use bevy::state::app::StatesPlugin;

    use crate::HollowCorePlugin;

    /// Creates a headless Bevy `App` using `MinimalPlugins` + `StatesPlugin` + `HollowCorePlugin`.
    pub fn headless_app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin, HollowCorePlugin));
        app
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quality_tier_debris_caps_match_gdd_budgets() {
        assert_eq!(QualityTier::High.max_debris_chunks(), 120);
        assert_eq!(QualityTier::Medium.max_debris_chunks(), 60);
        assert_eq!(QualityTier::Low.max_debris_chunks(), 40);
    }

    #[test]
    fn all_five_playable_classes_are_defined() {
        assert_eq!(CharacterClass::ALL.len(), 5);
    }

    #[test]
    fn headless_app_initializes_core_state_and_quality() {
        let mut app = testing::headless_app();
        app.update();

        let state = app.world().resource::<State<GameState>>();
        assert_eq!(*state.get(), GameState::Boot);

        let quality = app.world().resource::<QualityTier>();
        assert!(quality.max_debris_chunks() >= 40);
    }

    #[test]
    fn character_class_roundtrips_through_ron() {
        for class in CharacterClass::ALL {
            let encoded = ron::to_string(&class).expect("serialize class");
            let decoded: CharacterClass = ron::from_str(&encoded).expect("deserialize class");
            assert_eq!(decoded, class);
        }
    }
}
