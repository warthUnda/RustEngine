#![allow(non_snake_case, dead_code)]

use std::f32::consts::TAU;

use crate::coreSystems::{
    model::Geometry::vec3,
    systems::{
        bvh,
        physics::physicsConfigs::{
            HORIZONTAL_RAY_COUNT, HORIZONTAL_RAY_DISTANCE, LOWER_PART_OFFSET_Y, PLAYER_SPEED,
            SLIDE_STRENGTH, UPPER_PART_OFFSET_Y, VERTICAL_RAY_DISTANCE,
        },
    },
};

/// Result of a single character physics step.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PhysicsStepResult {
    pub new_position: vec3,
    pub displacement: vec3,
    pub horizontal_hits: usize,
    pub horizontal_misses: usize,
    pub hit_ceiling: bool,
    pub hit_ground: bool,
}

fn probe_horizontal_ring(origin: vec3, ray_count: usize, ray_distance: f32) -> (usize, usize, vec3) {
    if ray_count == 0 || !ray_distance.is_finite() || ray_distance <= 0.0 {
        return (0, 0, vec3::default());
    }

    let mut hits = 0_usize;
    let mut misses = 0_usize;
    let mut missed_dir_sum = vec3::default();
    let step_angle = TAU / (ray_count as f32);

    for i in 0..ray_count {
        let angle = step_angle * (i as f32);
        let dir = vec3::new(angle.cos(), 0.0, angle.sin());
        if bvh::raycast_triangle(origin, dir, ray_distance).is_some() {
            hits += 1;
        } else {
            misses += 1;
            missed_dir_sum = missed_dir_sum.add(dir);
        }
    }

    (hits, misses, missed_dir_sum)
}

fn resolve_horizontal_displacement(
    desired_xz: vec3,
    total_hits: usize,
    total_misses: usize,
    upper_misses: usize,
    lower_misses: usize,
    missed_dir_sum: vec3,
    slide_strength: f32,
) -> vec3 {
    if total_hits == 0 {
        return desired_xz;
    }

    let total_rays = total_hits + total_misses;
    if total_rays == 0 || upper_misses == 0 || lower_misses == 0 {
        return vec3::default();
    }

    let miss_ratio = (total_misses as f32) / (total_rays as f32);
    let slide_scale = miss_ratio * slide_strength.max(0.0);
    let desired_len = desired_xz.length();
    if desired_len <= 1e-6 {
        return vec3::default();
    }

    let open_len = missed_dir_sum.length();
    if open_len <= 1e-6 {
        return vec3::default();
    }

    let open_dir = missed_dir_sum.scale(1.0 / open_len);
    open_dir.scale(desired_len * slide_scale)
}

/// Steps character movement using `physicsConfigs`.
///
/// Fires `HORIZONTAL_RAY_COUNT` rays horizontally around both the upper and lower body parts,
/// plus one ray up from the upper part and one ray down from the lower part.
pub fn step(position: vec3, desired_direction: vec3, dt: f32) -> PhysicsStepResult {
    if !dt.is_finite() || dt <= 0.0 || !PLAYER_SPEED.is_finite() || PLAYER_SPEED <= 0.0 {
        return PhysicsStepResult {
            new_position: position,
            ..Default::default()
        };
    }

    let desired_move = if desired_direction.length() > 1e-6 {
        desired_direction.normalize().scale(PLAYER_SPEED * dt)
    } else {
        vec3::default()
    };

    let upper_origin = vec3::new(position.x, position.y + UPPER_PART_OFFSET_Y, position.z);
    let lower_origin = vec3::new(position.x, position.y + LOWER_PART_OFFSET_Y, position.z);

    let (upper_hits, upper_misses, upper_missed_sum) =
        probe_horizontal_ring(upper_origin, HORIZONTAL_RAY_COUNT, HORIZONTAL_RAY_DISTANCE);
    let (lower_hits, lower_misses, lower_missed_sum) =
        probe_horizontal_ring(lower_origin, HORIZONTAL_RAY_COUNT, HORIZONTAL_RAY_DISTANCE);

    let horizontal_hits = upper_hits + lower_hits;
    let horizontal_misses = upper_misses + lower_misses;
    let missed_dir_sum = upper_missed_sum.add(lower_missed_sum);

    let desired_xz = vec3::new(desired_move.x, 0.0, desired_move.z);
    let resolved_xz = resolve_horizontal_displacement(
        desired_xz,
        horizontal_hits,
        horizontal_misses,
        upper_misses,
        lower_misses,
        missed_dir_sum,
        SLIDE_STRENGTH,
    );

    let hit_ceiling = bvh::raycast_triangle(
        position,
        vec3::new(0.0, 1.0, 0.0),
        VERTICAL_RAY_DISTANCE,
    )
    .is_some()
        || bvh::raycast_triangle(
            upper_origin,
            vec3::new(0.0, 1.0, 0.0),
            VERTICAL_RAY_DISTANCE,
        )
        .is_some();
    let hit_ground = bvh::raycast_triangle(
        position,
        vec3::new(0.0, -1.0, 0.0),
        VERTICAL_RAY_DISTANCE,
    )
    .is_some()
        || bvh::raycast_triangle(
            lower_origin,
            vec3::new(0.0, -1.0, 0.0),
            VERTICAL_RAY_DISTANCE,
        )
        .is_some();

    let resolved_y = if (desired_move.y > 0.0 && hit_ceiling)
        || (desired_move.y < 0.0 && hit_ground)
    {
        0.0
    } else {
        desired_move.y
    };

    // Cast a direct sweep ray from the camera point (`position`) along the movement vector
    // so the camera stops cleanly in front of any obstacle instead of tunneling through it.
    const CAMERA_STOP_MARGIN: f32 = 0.25;
    let mut displacement = vec3::new(resolved_xz.x, resolved_y, resolved_xz.z);
    let move_len = displacement.length();
    if move_len > 1e-6 {
        let move_dir = displacement.scale(1.0 / move_len);
        if let Some(hit) = bvh::raycast_triangle(position, move_dir, move_len + CAMERA_STOP_MARGIN) {
            let allowed = (hit.distance - CAMERA_STOP_MARGIN).max(0.0).min(move_len);
            displacement = move_dir.scale(allowed);
        }
    }

    PhysicsStepResult {
        new_position: position.add(displacement),
        displacement,
        horizontal_hits,
        horizontal_misses,
        hit_ceiling,
        hit_ground,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coreSystems::{
        model::{changedInstances, verticeInfo::SHAPE_CUBE},
        systems::{
            bvh::core::reset_for_tests,
            ecs::{
                ecsComponents::{orientationComponent, positionComponent, settingComponent},
                ecsDataLayout::ecsLayout::{EcsBitfield, Position, Rotation},
                ecsStorage,
            },
        },
    };

    fn spawn_cube(id: usize, x: f32, y: f32, z: f32) {
        positionComponent::add(id, Position { x, y, z });
        orientationComponent::add(id, Rotation::default());
        settingComponent::add_flag(id, EcsBitfield::ACTIVE | EcsBitfield::RENDERABLE);
        settingComponent::set_shape(id, SHAPE_CUBE);
    }

    fn cleanup_entity(id: usize) {
        positionComponent::remove(id);
        orientationComponent::remove(id);
        settingComponent::clear(id);
    }

    #[test]
    fn open_space_moves_character_as_is_with_twenty_rays_per_part() {
        let _guard = ecsStorage::ECS_TEST_LOCK.lock().unwrap();
        changedInstances::reset_for_tests();
        reset_for_tests();
        bvh::stepBvh();

        let start = vec3::new(0.0, 0.0, 0.0);
        let dir = vec3::new(0.0, 0.0, -1.0);
        let dt = 0.2;
        let res = step(start, dir, dt);

        assert_eq!(res.horizontal_hits, 0);
        assert_eq!(res.horizontal_misses, HORIZONTAL_RAY_COUNT * 2);
        assert!(!res.hit_ceiling);
        assert!(!res.hit_ground);
        assert!((res.displacement.z - (-PLAYER_SPEED * dt)).abs() < 1e-4);
        assert!((res.new_position.z - (-PLAYER_SPEED * dt)).abs() < 1e-4);

        changedInstances::reset_for_tests();
        reset_for_tests();
    }

    #[test]
    fn horizontal_hit_slides_toward_missed_rays_and_scales_by_miss_ratio() {
        let _guard = ecsStorage::ECS_TEST_LOCK.lock().unwrap();
        changedInstances::reset_for_tests();
        reset_for_tests();

        let id = 220;
        spawn_cube(id, 0.65, 0.0, -0.85);
        changedInstances::check_changed_parts();
        bvh::stepBvh();

        let start = vec3::new(0.0, 0.0, 0.0);
        let desired = vec3::new(0.0, 0.0, -1.0);
        let dt = 0.2;
        let res = step(start, desired, dt);

        assert!(res.horizontal_hits > 0, "expected front-right rays to hit cube");
        assert!(res.horizontal_misses > 0, "expected open rays to miss");
        assert!(
            res.displacement.x < -1e-3,
            "expected leftward slide toward missed rays, got {:?}",
            res.displacement
        );
        assert!(res.displacement.length() < PLAYER_SPEED * dt);

        cleanup_entity(id);
        changedInstances::reset_for_tests();
        reset_for_tests();
    }

    #[test]
    fn head_on_wall_hit_slides_in_direction_most_missed_rays_point() {
        let _guard = ecsStorage::ECS_TEST_LOCK.lock().unwrap();
        changedInstances::reset_for_tests();
        reset_for_tests();

        // Cube directly in front (-Z): rays toward -Z hit, most missed rays point toward +Z.
        let id = 224;
        spawn_cube(id, 0.0, 0.0, -0.85);
        changedInstances::check_changed_parts();
        bvh::stepBvh();

        let dt = 0.2;
        let res = step(vec3::default(), vec3::new(0.0, 0.0, -1.0), dt);

        assert!(res.horizontal_hits > 0);
        assert!(res.horizontal_misses > 0);
        assert!(
            res.displacement.z > 1e-3,
            "expected slide toward +Z (direction most missed rays point), got {:?}",
            res.displacement
        );
        let expected_ratio =
            (res.horizontal_misses as f32) / ((res.horizontal_hits + res.horizontal_misses) as f32);
        let expected_speed = PLAYER_SPEED * dt * expected_ratio * SLIDE_STRENGTH;
        assert!((res.displacement.length() - expected_speed).abs() < 1e-4);

        cleanup_entity(id);
        changedInstances::reset_for_tests();
        reset_for_tests();
    }

    #[test]
    fn upper_and_lower_parts_fire_up_and_down_rays_to_block_vertical_motion() {
        let _guard = ecsStorage::ECS_TEST_LOCK.lock().unwrap();
        changedInstances::reset_for_tests();
        reset_for_tests();

        let ceiling_id = 221;
        let floor_id = 222;
        spawn_cube(ceiling_id, 0.0, 1.4, 0.0);
        spawn_cube(floor_id, 0.0, -1.4, 0.0);
        changedInstances::check_changed_parts();
        bvh::stepBvh();

        let start = vec3::new(0.0, 0.0, 0.0);
        let up_res = step(start, vec3::new(0.0, 1.0, 0.0), 0.2);
        assert!(up_res.hit_ceiling);
        assert!(up_res.hit_ground);
        assert!(up_res.displacement.y.abs() < 1e-5);

        let down_res = step(start, vec3::new(0.0, -1.0, 0.0), 0.2);
        assert!(down_res.hit_ceiling);
        assert!(down_res.hit_ground);
        assert!(down_res.displacement.y.abs() < 1e-5);

        cleanup_entity(ceiling_id);
        cleanup_entity(floor_id);
        changedInstances::reset_for_tests();
        reset_for_tests();
    }

    #[test]
    fn camera_ray_stops_before_penetrating_wall_even_at_high_speed() {
        let _guard = ecsStorage::ECS_TEST_LOCK.lock().unwrap();
        use crate::coreSystems::systems::ecs::{
            ecsComponents::sizeComponent,
            ecsDataLayout::ecsLayout::Size,
        };

        changedInstances::reset_for_tests();
        reset_for_tests();

        let wall_id = 223;
        // Wide wall at z = -4.0 with thickness 2.0 -> front face at z = -3.0.
        spawn_cube(wall_id, 0.0, 0.0, -4.0);
        sizeComponent::add(wall_id, Size { x: 20.0, y: 10.0, z: 2.0 });
        changedInstances::check_changed_parts();
        bvh::stepBvh();

        // Start at origin and move straight into the wall with a large step (25 * 0.5 = 12.5 units).
        let start = vec3::new(0.0, 0.0, 0.0);
        let res = step(start, vec3::new(0.0, 0.0, -1.0), 0.5);

        assert!(
            res.new_position.z > -3.0,
            "camera tunneled through wall! new_position = {:?}",
            res.new_position
        );

        sizeComponent::remove(wall_id);
        cleanup_entity(wall_id);
        changedInstances::reset_for_tests();
        reset_for_tests();
    }
}
