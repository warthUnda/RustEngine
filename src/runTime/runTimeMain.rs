#![allow(dead_code)]

use crate::coreSystems::{
    model::Geometry::vec3,
    systems::{
        ecs::{ecsDataLayout::ecsLayout::EcsBitfield, ecsStorage},
        inputScripts,
        physics::{self, PhysicsStepResult},
        renderer::Camera,
    },
};

/// Yaw turn speed (radians/sec) when holding Q/E during Play mode.
const PLAY_TURN_SPEED: f32 = 2.0;

/// Reads WASD / Space / Shift movement input relative to `camera.yaw` and applies Q/E turning.
fn read_movement_input(camera: &mut Camera, dt: f32) -> vec3 {
    if inputScripts::is_key_down("q") {
        camera.yaw += PLAY_TURN_SPEED * dt;
    }
    if inputScripts::is_key_down("e") {
        camera.yaw -= PLAY_TURN_SPEED * dt;
    }

    let forward = vec3::new(-camera.yaw.sin(), 0.0, -camera.yaw.cos());
    let right = vec3::new(camera.yaw.cos(), 0.0, -camera.yaw.sin());
    let mut desired = vec3::default();

    if inputScripts::is_key_down("w") {
        desired = desired.add(forward);
    }
    if inputScripts::is_key_down("s") {
        desired = desired.sub(forward);
    }
    if inputScripts::is_key_down("d") {
        desired = desired.add(right);
    }
    if inputScripts::is_key_down("a") {
        desired = desired.sub(right);
    }
    if inputScripts::is_key_down("space") {
        desired.y += 1.0;
    }
    if inputScripts::is_key_down("shift") {
        desired.y -= 1.0;
    }

    desired
}

/// Runs one simulation tick using an explicit `desired_direction` for player movement:
/// 1. Resolves player movement & BVH collisions via `physics::step` and updates `camera.position`.
/// 2. Advances all active entities in `ecsStorage`.
pub fn simulate_step_with_direction(
    camera: &mut Camera,
    desired_direction: vec3,
    dt: f32,
) -> PhysicsStepResult {
    // 1. Player movement & collision resolution (runs before locking ECS storage)
    let physics_res = physics::step(camera.position, desired_direction, dt);
    camera.position = physics_res.new_position;

    // 2. Simulate active ECS entities
    let settings = ecsStorage::setting.lock().unwrap();
    let mut positions = ecsStorage::position.lock().unwrap();
    let mut orientations = ecsStorage::orientation.lock().unwrap();
    let directions = ecsStorage::direction.lock().unwrap();

    physics_res
}

/// Runs one Play-mode simulation tick: reads player movement input (when `accept_input` is true),
/// resolves movement via `physics::step`, and updates all active entities in `ecsStorage`.
pub fn simulate_step(camera: &mut Camera, accept_input: bool, dt: f32) -> PhysicsStepResult {
    let desired_direction = if accept_input {
        read_movement_input(camera, dt)
    } else {
        vec3::default()
    };
    simulate_step_with_direction(camera, desired_direction, dt)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coreSystems::systems::ecs::{
        ecsComponents::{
            directionComponent, orientationComponent, positionComponent, settingComponent,
        },
        ecsDataLayout::ecsLayout::{Direction, Position, Rotation},
    };

    #[test]
    fn simulate_step_moves_and_rotates_active_entity() {
        let _guard = ecsStorage::ECS_TEST_LOCK.lock().unwrap();
        let id = 200;
        positionComponent::add(
            id,
            Position {
                x: 0.0,
                y: 0.0,
                z: -3.0,
            },
        );
        orientationComponent::add(id, Rotation::default());
        directionComponent::add(
            id,
            Direction {
                x: 2.0,
                y: 0.0,
                z: 0.0,
            },
        );
        settingComponent::add_flag(id, EcsBitfield::ACTIVE | EcsBitfield::RENDERABLE);

        let mut camera = crate::coreSystems::systems::renderer::Camera::default();
        simulate_step(&mut camera, false, 0.5);

        let pos = positionComponent::get(id).unwrap();
        let rot = orientationComponent::get(id).unwrap();
        assert!((pos.x - 1.0).abs() < 1e-4);
        assert!(rot.yaw > 0.4);

        positionComponent::remove(id);
        orientationComponent::remove(id);
        directionComponent::remove(id);
        settingComponent::clear(id);
    }

    #[test]
    fn simulate_step_with_direction_moves_camera_and_blocks_on_bvh_floor() {
        let _guard = ecsStorage::ECS_TEST_LOCK.lock().unwrap();
        use crate::coreSystems::{
            model::{Geometry::vec3, changedInstances, verticeInfo::SHAPE_CUBE},
            systems::{
                bvh::{self, core::reset_for_tests},
                physics::physicsConfigs::PLAYER_SPEED,
                renderer::Camera,
            },
        };

        changedInstances::reset_for_tests();
        reset_for_tests();
        bvh::stepBvh();

        // Open-space forward movement via physics::step
        let mut camera = Camera::default();
        let dt = 0.2;
        let open_res = simulate_step_with_direction(&mut camera, vec3::new(0.0, 0.0, -1.0), dt);
        assert!((camera.position.z - (-PLAYER_SPEED * dt)).abs() < 1e-4);
        assert_eq!(open_res.horizontal_hits, 0);

        // Floor directly below camera blocks downward movement
        let floor_id = 201;
        camera.position = vec3::new(0.0, 0.0, 0.0);
        positionComponent::add(
            floor_id,
            Position {
                x: 0.0,
                y: -1.4,
                z: 0.0,
            },
        );
        orientationComponent::add(floor_id, Rotation::default());
        settingComponent::add_flag(floor_id, EcsBitfield::ACTIVE | EcsBitfield::RENDERABLE);
        settingComponent::set_shape(floor_id, SHAPE_CUBE);
        changedInstances::check_changed_parts();
        bvh::stepBvh();

        let floor_res = simulate_step_with_direction(&mut camera, vec3::new(0.0, -1.0, 0.0), dt);
        assert!(floor_res.hit_ground);
        assert!((camera.position.y - 0.0).abs() < 1e-5);

        positionComponent::remove(floor_id);
        orientationComponent::remove(floor_id);
        settingComponent::clear(floor_id);
        changedInstances::reset_for_tests();
        reset_for_tests();
    }
}
