#![allow(non_snake_case)]

use crate::coreSystems::{
    model::changedInstances::{self, ChangeFlags},
    systems::{
        bvh::core::{
            bvhLibrary::{BVH_STATE, build_entity_record, record_matches_ecs},
            bvhRebuild::rebuild_nodes,
        },
        ecs::{ecsConfigs::MAX_ENTITIES, ecsStorage},
    },
};

/// Syncs BVH records directly from `changedInstances` / `ecsStorage` and rebuilds the BVH tree
/// whenever active parts were added, removed, moved, rotated, or reshaped.
pub fn stepBvh() {
    let frame_now = changedInstances::frame_index();
    let mut dirty_ids = Vec::new();
    changedInstances::for_each_changed(|id, flags| {
        if flags.has_any(
            ChangeFlags::ACTIVE
                | ChangeFlags::POSITION
                | ChangeFlags::ORIENTATION
                | ChangeFlags::SHAPE
                | ChangeFlags::SETTING,
        ) {
            dirty_ids.push(id);
        }
    });

    // Canonical lock order: ecsStorage (setting -> position -> orientation -> size) -> BVH_STATE.
    let settings = ecsStorage::setting.lock().unwrap();
    let positions = ecsStorage::position.lock().unwrap();
    let orientations = ecsStorage::orientation.lock().unwrap();
    let sizes = ecsStorage::size.lock().unwrap();
    let mut state = BVH_STATE.lock().unwrap();

    let count = settings.len().min(MAX_ENTITIES);
    let mut needs_rebuild = false;

    if !state.initialized {
        for id in 0..count {
            state.slots[id] = build_entity_record(
                id,
                settings[id].bits,
                positions[id],
                orientations[id],
                sizes[id],
            );
        }
        state.initialized = true;
        needs_rebuild = true;
    } else if frame_now != state.last_changed_frame {
        for &id in &dirty_ids {
            if id < count {
                state.slots[id] = build_entity_record(
                    id,
                    settings[id].bits,
                    positions[id],
                    orientations[id],
                    sizes[id],
                );
                needs_rebuild = true;
            }
        }
    } else {
        for id in 0..count {
            if !record_matches_ecs(
                state.slots[id].as_ref(),
                settings[id].bits,
                positions[id],
                orientations[id],
                sizes[id],
            ) {
                state.slots[id] = build_entity_record(
                    id,
                    settings[id].bits,
                    positions[id],
                    orientations[id],
                    sizes[id],
                );
                needs_rebuild = true;
            }
        }
    }

    state.last_changed_frame = frame_now;
    if needs_rebuild {
        let state = &mut *state;
        state.active_records.clear();
        for (id, slot) in state.slots.iter().enumerate() {
            if slot.is_some() {
                state.active_records.push(id);
            }
        }
        let slots = &state.slots;
        rebuild_nodes(&mut state.active_records, &mut state.nodes, |id| {
            slots[id].as_ref().unwrap().aabb
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coreSystems::{
        model::{Geometry::vec3, verticeInfo::SHAPE_CUBE},
        systems::{
            bvh::core::{active_entity_count, raycast_aabb, raycast_triangle, reset_for_tests},
            ecs::{
                ecsComponents::{positionComponent, settingComponent},
                ecsDataLayout::ecsLayout::{EcsBitfield, Position},
            },
        },
    };

    #[test]
    fn step_bvh_handles_standalone_moves_and_removals() {
        let _guard = ecsStorage::ECS_TEST_LOCK.lock().unwrap();
        changedInstances::reset_for_tests();
        reset_for_tests();

        let id = 170;
        positionComponent::add(id, Position { x: 0.0, y: 0.0, z: -6.0 });
        settingComponent::add_flag(id, EcsBitfield::ACTIVE | EcsBitfield::RENDERABLE);
        settingComponent::set_shape(id, SHAPE_CUBE);

        stepBvh();
        assert_eq!(active_entity_count(), 1);
        assert!(raycast_triangle(vec3::default(), vec3::new(0.0, 0.0, -1.0), 20.0).is_some());

        // Move without calling changedInstances::check_changed_parts() directly.
        positionComponent::set(id, Position { x: -3.0, y: 0.0, z: -6.0 });
        stepBvh();
        assert!(raycast_aabb(vec3::default(), vec3::new(0.0, 0.0, -1.0), 20.0).is_none());
        assert!(
            raycast_triangle(vec3::new(-3.0, 0.0, 0.0), vec3::new(0.0, 0.0, -1.0), 20.0).is_some()
        );

        positionComponent::remove(id);
        settingComponent::clear(id);
        stepBvh();
        assert_eq!(active_entity_count(), 0);

        changedInstances::reset_for_tests();
        reset_for_tests();
    }

    #[test]
    fn bvh_raycast_respects_entity_size() {
        let _guard = ecsStorage::ECS_TEST_LOCK.lock().unwrap();
        use crate::coreSystems::systems::ecs::{
            ecsComponents::sizeComponent,
            ecsDataLayout::ecsLayout::Size,
        };

        changedInstances::reset_for_tests();
        reset_for_tests();

        let id = 171;
        // Wide wall centered at (0, 0, -4) with size (20, 10, 2) -> spans X [-10, 10], Z [-5, -3].
        positionComponent::add(id, Position { x: 0.0, y: 0.0, z: -4.0 });
        sizeComponent::add(id, Size { x: 20.0, y: 10.0, z: 2.0 });
        settingComponent::add_flag(id, EcsBitfield::ACTIVE | EcsBitfield::RENDERABLE);
        settingComponent::set_shape(id, SHAPE_CUBE);

        stepBvh();

        // Ray at x = 5.0 misses a 1x1x1 unit cube at x = 0, but MUST hit the 20-wide wall at z = -3.0.
        let hit = raycast_triangle(vec3::new(5.0, 0.0, 0.0), vec3::new(0.0, 0.0, -1.0), 20.0)
            .expect("expected ray at x=5 to hit 20-wide scaled wall");
        assert_eq!(hit.entity_id, id);
        assert!((hit.distance - 3.0).abs() < 1e-3);

        positionComponent::remove(id);
        sizeComponent::remove(id);
        settingComponent::clear(id);
        stepBvh();
        changedInstances::reset_for_tests();
        reset_for_tests();
    }
}
