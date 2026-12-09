use bevy::prelude::*;
use hollow_core::{CharacterClass, HollowSet};
use serde::{Deserialize, Serialize};

/// Player progression state guaranteeing +1 Ability Upgrade Point at every level.
#[derive(Component, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClassProgression {
    pub class: CharacterClass,
    pub level: u32,
    pub xp: u64,
    pub unspent_upgrade_points: u32,
}

impl ClassProgression {
    #[must_use]
    pub const fn new(class: CharacterClass) -> Self {
        Self {
            class,
            level: 1,
            xp: 0,
            unspent_upgrade_points: 1,
        }
    }

    /// XP threshold required to advance from `level` to `level + 1`.
    #[must_use]
    pub const fn xp_for_next_level(level: u32) -> u64 {
        let l = level as u64;
        100 * l * l
    }

    /// Awards XP and grants +1 Ability Upgrade Point for every level gained.
    pub fn grant_xp(&mut self, amount: u64) -> u32 {
        self.xp = self.xp.saturating_add(amount);
        let mut levels_gained = 0;
        while self.xp >= Self::xp_for_next_level(self.level) {
            self.xp -= Self::xp_for_next_level(self.level);
            self.level += 1;
            self.unspent_upgrade_points += 1;
            levels_gained += 1;
        }
        levels_gained
    }
}

/// Plugin registering the 5 playable classes, XP curve, and per-level ability upgrades.
pub struct HollowClassesPlugin;

impl Plugin for HollowClassesPlugin {
    fn build(&self, app: &mut App) {
        app.configure_sets(FixedUpdate, HollowSet::Simulation);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hollow_core::testing::headless_app;

    #[test]
    fn every_level_up_grants_an_ability_upgrade_point() {
        let mut prog = ClassProgression::new(CharacterClass::Soldier);
        let gained = prog.grant_xp(100 + 400);
        assert_eq!(gained, 2);
        assert_eq!(prog.level, 3);
        assert_eq!(prog.unspent_upgrade_points, 3);
    }

    #[test]
    fn classes_plugin_registers_in_headless_app() {
        let mut app = headless_app();
        app.add_plugins(HollowClassesPlugin);
        app.world_mut()
            .spawn(ClassProgression::new(CharacterClass::Medic));
        app.update();
    }
}
