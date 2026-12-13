#![allow(non_snake_case, dead_code)]

use std::sync::{LazyLock, Mutex};

use crate::coreSystems::{
    model::changedInstances::changedData::{
        ChangeFlags, ChangedEntry, EntitySnapshot, diff_snapshots,
    },
    systems::ecs::{ecsConfigs::MAX_ENTITIES, ecsStorage},
};

struct ChangedTable {
    prev: Vec<EntitySnapshot>,
    flags: Vec<ChangeFlags>,
    changed_ids: Vec<usize>,
    frame: u64,
}

impl ChangedTable {
    fn new() -> Self {
        Self {
            prev: vec![EntitySnapshot::default(); MAX_ENTITIES],
            flags: vec![ChangeFlags::default(); MAX_ENTITIES],
            changed_ids: Vec::with_capacity(MAX_ENTITIES),
            frame: 0,
        }
    }

    #[cfg(test)]
    fn reset(&mut self) {
        self.prev.fill(EntitySnapshot::default());
        self.flags.fill(ChangeFlags::default());
        self.changed_ids.clear();
        self.frame = 0;
    }
}

/// Private singleton table storing per-ID change flags for the latest frame.
/// Scripts cannot mutate this table directly; only `check_changed_parts()` updates it.
static CHANGED_TABLE: LazyLock<Mutex<ChangedTable>> =
    LazyLock::new(|| Mutex::new(ChangedTable::new()));

/// Diffs current `ecsStorage` state against the previous frame snapshot and updates the
/// singleton `CHANGED_TABLE` in place (zero hot-path allocations).
pub fn check_changed_parts() {
    // Canonical lock order: setting -> position -> orientation -> direction -> visual -> CHANGED_TABLE.
    let settings = ecsStorage::setting.lock().unwrap();
    let positions = ecsStorage::position.lock().unwrap();
    let orientations = ecsStorage::orientation.lock().unwrap();
    let directions = ecsStorage::direction.lock().unwrap();
    let visuals = ecsStorage::visual.lock().unwrap();
    let mut table = CHANGED_TABLE.lock().unwrap();

    table.changed_ids.clear();
    let count = settings.len().min(MAX_ENTITIES);

    for id in 0..count {
        let curr = EntitySnapshot {
            setting: settings[id],
            position: positions[id],
            orientation: orientations[id],
            direction: directions[id],
            visual: visuals[id],
        };
        let delta = diff_snapshots(&table.prev[id], &curr);
        table.flags[id] = delta;
        if !delta.is_empty() {
            table.changed_ids.push(id);
            table.prev[id] = curr;
        }
    }

    table.frame = table.frame.wrapping_add(1);
}

/// Returns the `ChangeFlags` recorded for entity `id` on the latest frame.
pub fn get_changed(id: usize) -> ChangeFlags {
    CHANGED_TABLE
        .lock()
        .unwrap()
        .flags
        .get(id)
        .copied()
        .unwrap_or_default()
}

/// Returns `true` if entity `id` had any change on the latest frame.
pub fn has_changed(id: usize) -> bool {
    !get_changed(id).is_empty()
}

/// Returns `true` if `flag` changed for entity `id` on the latest frame.
pub fn has_flag(id: usize, flag: u32) -> bool {
    get_changed(id).has(flag)
}

/// Returns a copy of all entity IDs that changed on the latest frame (ascending order).
pub fn changed_ids() -> Vec<usize> {
    CHANGED_TABLE.lock().unwrap().changed_ids.clone()
}

/// Returns `(id, flags)` for every entity that changed on the latest frame.
pub fn changed_entries() -> Vec<ChangedEntry> {
    let table = CHANGED_TABLE.lock().unwrap();
    table
        .changed_ids
        .iter()
        .map(|&id| ChangedEntry {
            id,
            flags: table.flags[id],
        })
        .collect()
}

/// Returns a read-only copy of the full `MAX_ENTITIES` change-flag table indexed by entity ID.
pub fn all_changed() -> Vec<ChangeFlags> {
    CHANGED_TABLE.lock().unwrap().flags.clone()
}

/// Visits every `(id, flags)` pair that changed on the latest frame without allocating.
pub fn for_each_changed<F: FnMut(usize, ChangeFlags)>(mut f: F) {
    let table = CHANGED_TABLE.lock().unwrap();
    for &id in &table.changed_ids {
        f(id, table.flags[id]);
    }
}

/// Returns the number of entities that changed on the latest frame.
pub fn changed_count() -> usize {
    CHANGED_TABLE.lock().unwrap().changed_ids.len()
}

/// Returns the number of frames processed by `check_changed_parts()`.
pub fn frame_index() -> u64 {
    CHANGED_TABLE.lock().unwrap().frame
}

#[cfg(test)]
pub(crate) fn reset_for_tests() {
    CHANGED_TABLE.lock().unwrap().reset();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coreSystems::systems::ecs::{
        ecsComponents::{
            directionComponent, orientationComponent, positionComponent, settingComponent,
            visualComponent,
        },
        ecsDataLayout::ecsLayout::{Direction, EcsBitfield, Position, Rotation},
    };

    #[test]
    fn checker_tracks_add_modify_idle_and_remove_across_frames() {
        let _guard = ecsStorage::ECS_TEST_LOCK.lock().unwrap();
        reset_for_tests();

        let id = 150;
        positionComponent::add(
            id,
            Position {
                x: 1.0,
                y: 2.0,
                z: -3.0,
            },
        );
        orientationComponent::add(id, Rotation::default());
        directionComponent::add(
            id,
            Direction {
                x: 0.5,
                y: 0.0,
                z: 0.0,
            },
        );
        visualComponent::set_rgb(id, 12, 34, 56);
        settingComponent::add_flag(id, EcsBitfield::ACTIVE | EcsBitfield::RENDERABLE);

        // Frame 1: added entity detected.
        check_changed_parts();
        assert_eq!(frame_index(), 1);
        assert_eq!(changed_ids(), vec![id]);
        assert!(has_flag(id, ChangeFlags::ACTIVE));
        assert!(has_flag(id, ChangeFlags::POSITION));
        assert!(has_flag(id, ChangeFlags::ORIENTATION));
        assert!(has_flag(id, ChangeFlags::DIRECTION));
        assert!(has_flag(id, ChangeFlags::VISUAL));

        // Frame 2: no mutations -> table clears for this frame.
        check_changed_parts();
        assert_eq!(frame_index(), 2);
        assert!(changed_ids().is_empty());
        assert!(!has_changed(id));

        // Frame 3: translate position -> only POSITION reported.
        positionComponent::translate(id, 2.0, 0.0, 0.0);
        check_changed_parts();
        assert_eq!(
            changed_entries(),
            vec![ChangedEntry {
                id,
                flags: ChangeFlags::new(ChangeFlags::POSITION),
            }]
        );

        let mut visited = Vec::new();
        for_each_changed(|changed_id, flags| visited.push((changed_id, flags)));
        assert_eq!(visited, vec![(id, ChangeFlags::new(ChangeFlags::POSITION))]);
        assert_eq!(all_changed()[id], ChangeFlags::new(ChangeFlags::POSITION));

        // Frame 4: deactivate/clear entity -> ACTIVE & component removals reported.
        positionComponent::remove(id);
        orientationComponent::remove(id);
        directionComponent::remove(id);
        visualComponent::remove(id);
        settingComponent::clear(id);
        check_changed_parts();
        assert!(has_flag(id, ChangeFlags::ACTIVE));
        assert!(has_flag(id, ChangeFlags::SETTING));

        // Frame 5: cleared slot stays quiet.
        check_changed_parts();
        assert!(changed_ids().is_empty());
        assert_eq!(get_changed(MAX_ENTITIES + 10), ChangeFlags::default());

        reset_for_tests();
    }
}
