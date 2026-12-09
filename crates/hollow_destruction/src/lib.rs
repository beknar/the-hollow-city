use std::collections::VecDeque;

use bevy::prelude::*;
use hollow_core::HollowSet;

/// Capped ring buffer preventing unbounded debris entities on Android and WebGPU.
#[derive(Resource, Debug, Default)]
pub struct DebrisPool {
    active: VecDeque<Entity>,
}

impl DebrisPool {
    pub fn push(&mut self, entity: Entity, cap: usize) -> Option<Entity> {
        let evicted = if self.active.len() >= cap {
            self.active.pop_front()
        } else {
            None
        };
        self.active.push_back(entity);
        evicted
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.active.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.active.is_empty()
    }
}

/// Plugin registering destructible entity HP, fracture swapping, and pooled debris physics.
pub struct HollowDestructionPlugin;

impl Plugin for HollowDestructionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<DebrisPool>()
            .configure_sets(FixedUpdate, HollowSet::Destruction);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hollow_core::{QualityTier, testing::headless_app};

    #[test]
    fn debris_pool_enforces_quality_tier_cap() {
        let mut app = headless_app();
        app.add_plugins(HollowDestructionPlugin);
        let cap = QualityTier::Low.max_debris_chunks();

        let mut evicted_count = 0;
        for _ in 0..(cap + 15) {
            let e = app.world_mut().spawn_empty().id();
            let mut pool = app.world_mut().resource_mut::<DebrisPool>();
            if pool.push(e, cap).is_some() {
                evicted_count += 1;
            }
        }

        assert_eq!(evicted_count, 15);
        assert_eq!(app.world().resource::<DebrisPool>().len(), cap);
    }
}
