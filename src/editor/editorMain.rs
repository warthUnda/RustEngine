//! Per-frame editor orchestration: input, Play simulation, ECS change tracking, BVH sync,
//! and collecting GPU `RenderInstance`s for the `glow` OpenGL renderer.

use crate::{
    coreSystems::{
        model::changedInstances,
        subSystems::camera,
        systems::{
            bvh,
            renderer::{Camera, RenderInstance, collect_render_instances_into},
        },
    },
    runTime::runTimeMain,
};

/// Background clear color for the OpenGL 3D viewport (`#101016` in linear RGBA).
pub const EDITOR_CLEAR_COLOR: [f32; 4] = [
    0x10 as f32 / 255.0,
    0x10 as f32 / 255.0,
    0x16 as f32 / 255.0,
    1.0,
];

/// Advances one editor frame and fills `instances` with every `RENDERABLE` ECS entity.
/// When `is_playing` is `true`, delegates player movement + simulation to `runTimeMain::simulate_step`.
/// Returns the total triangle count submitted for the OpenGL pass.
pub fn step_editor_frame(
    instances: &mut Vec<RenderInstance>,
    camera: &mut Camera,
    accept_input: bool,
    is_playing: bool,
    dt: f32,
) -> usize {
    if is_playing {
        // Ensure BVH has current scene geometry before physics raycasts run.
        changedInstances::check_changed_parts();
        bvh::stepBvh();
        runTimeMain::simulate_step(camera, accept_input, dt);
    } else if accept_input {
        camera::step(camera);
    }
    changedInstances::check_changed_parts();
    bvh::stepBvh();
    collect_render_instances_into(instances)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coreSystems::{
        model::{Geometry::vec3, verticeInfo::SHAPE_CUBE},
        systems::ecs::{
            ecsComponents::{positionComponent, settingComponent, visualComponent},
            ecsDataLayout::ecsLayout::{EcsBitfield, Position},
        },
    };

    #[test]
    fn step_editor_frame_collects_instances_from_ecs_storage() {
        let _guard = crate::coreSystems::systems::ecs::ecsStorage::ECS_TEST_LOCK
            .lock()
            .unwrap();
        let id = 100;
        positionComponent::add(id, Position { x: 0.0, y: 0.0, z: -2.0 });
        visualComponent::set_rgb(id, 0x11, 0xCC, 0x44);
        settingComponent::add_flag(id, EcsBitfield::ACTIVE | EcsBitfield::RENDERABLE);
        settingComponent::set_shape(id, SHAPE_CUBE);

        let mut instances = Vec::new();
        let mut camera = Camera::default();
        let rendered_tris = step_editor_frame(&mut instances, &mut camera, false, false, 0.016);

        assert!(rendered_tris >= 12);
        assert!(instances.iter().any(|i| i.shape_id == SHAPE_CUBE as usize));

        positionComponent::remove(id);
        visualComponent::remove(id);
        settingComponent::clear(id);
    }

    #[test]
    fn step_editor_frame_updates_changed_instances_each_frame() {
        let _guard = crate::coreSystems::systems::ecs::ecsStorage::ECS_TEST_LOCK
            .lock()
            .unwrap();
        use crate::coreSystems::{
            model::changedInstances::{self, ChangeFlags},
            systems::ecs::{
                ecsComponents::{directionComponent, orientationComponent},
                ecsDataLayout::ecsLayout::{Direction, Rotation},
            },
        };

        changedInstances::reset_for_tests();
        let id = 101;
        positionComponent::add(id, Position { x: 0.0, y: 0.0, z: -2.0 });
        orientationComponent::add(id, Rotation::default());
        directionComponent::add(id, Direction { x: 1.0, y: 0.0, z: 0.0 });
        visualComponent::set_rgb(id, 0xAA, 0x55, 0x22);
        settingComponent::add_flag(id, EcsBitfield::ACTIVE | EcsBitfield::RENDERABLE);
        settingComponent::set_shape(id, SHAPE_CUBE);

        let mut instances = Vec::new();
        let mut camera = Camera::default();

        // Frame 1: newly populated entity appears in changedInstances.
        step_editor_frame(&mut instances, &mut camera, false, false, 0.016);
        assert!(changedInstances::has_changed(id));
        let frame1_flags = changedInstances::get_changed(id);
        assert!(frame1_flags.has(ChangeFlags::ACTIVE));
        assert!(frame1_flags.has(ChangeFlags::POSITION));
        assert!(frame1_flags.has(ChangeFlags::VISUAL));

        // Frame 2: idle frame (not playing, no edits) clears previous changes.
        step_editor_frame(&mut instances, &mut camera, false, false, 0.016);
        assert!(!changedInstances::has_changed(id));
        assert_eq!(changedInstances::changed_count(), 0);

        // Frame 3: playing frame moves and rotates entity, reporting only what changed.
        step_editor_frame(&mut instances, &mut camera, false, true, 0.1);
        let frame3_flags = changedInstances::get_changed(id);
        assert!(frame3_flags.has(ChangeFlags::POSITION));
        assert!(frame3_flags.has(ChangeFlags::ORIENTATION));
        assert!(!frame3_flags.has(ChangeFlags::VISUAL));

        positionComponent::remove(id);
        orientationComponent::remove(id);
        directionComponent::remove(id);
        visualComponent::remove(id);
        settingComponent::clear(id);
        changedInstances::reset_for_tests();
    }

    #[test]
    fn step_editor_frame_updates_bvh_for_raycasts() {
        let _guard = crate::coreSystems::systems::ecs::ecsStorage::ECS_TEST_LOCK
            .lock()
            .unwrap();
        use crate::coreSystems::{
            model::changedInstances,
            systems::bvh::{self, core::{raycast_aabb, raycast_triangle}},
        };

        changedInstances::reset_for_tests();
        let id = 102;
        positionComponent::add(id, Position { x: 0.0, y: 0.0, z: -4.0 });
        settingComponent::add_flag(id, EcsBitfield::ACTIVE | EcsBitfield::RENDERABLE);
        settingComponent::set_shape(id, SHAPE_CUBE);

        let mut instances = Vec::new();
        let mut camera = Camera::default();
        step_editor_frame(&mut instances, &mut camera, false, false, 0.016);

        let aabb_hit = raycast_aabb(vec3::new(0.0, 0.0, 0.0), vec3::new(0.0, 0.0, -1.0), 100.0)
            .expect("expected AABB hit");
        assert_eq!(aabb_hit.entity_id, id);

        let tri_hit = raycast_triangle(vec3::new(0.0, 0.0, 0.0), vec3::new(0.0, 0.0, -1.0), 100.0)
            .expect("expected triangle hit");
        assert_eq!(tri_hit.entity_id, id);

        positionComponent::remove(id);
        settingComponent::clear(id);
        bvh::stepBvh();
        bvh::core::reset_for_tests();
        changedInstances::reset_for_tests();
    }

    #[test]
    fn cross_build_replaces_ecs_from_json_over_local_tcp() {
        let _guard = crate::coreSystems::systems::ecs::ecsStorage::ECS_TEST_LOCK
            .lock()
            .unwrap();
        use std::io::{Read, Write};
        use std::net::TcpStream;
        use crate::editor::gui::crossBuild::studioBuildServer::{
            StudioBuildServer, replace_ecs_from_json,
        };

        let stale_id = 55;
        positionComponent::add(stale_id, Position { x: 9.0, y: 9.0, z: -9.0 });
        settingComponent::add_flag(stale_id, EcsBitfield::ACTIVE | EcsBitfield::RENDERABLE);

        let server = StudioBuildServer::bind("127.0.0.1:0").expect("bind ephemeral local port");
        let addr = server.local_addr();

        let body = r#"{"parts":[{"id":2,"shape":"sphere","position":{"x":1.5,"y":2.5,"z":-5.0},"visual":{"r":10,"g":20,"b":30}}]}"#;
        let request = format!(
            "POST / HTTP/1.1\r\nHost: localhost\r\nContent-Length: {}\r\n\r\n{}",
            body.len(),
            body
        );

        let mut stream = TcpStream::connect(addr).expect("connect to studio build port");
        stream.write_all(request.as_bytes()).unwrap();
        stream.flush().unwrap();

        let mut response = String::new();
        stream.read_to_string(&mut response).unwrap();
        assert!(response.starts_with("HTTP/1.1 200 OK"));

        server.stop();

        assert_eq!(positionComponent::get(stale_id), None);
        assert_eq!(
            positionComponent::get(2),
            Some(Position { x: 1.5, y: 2.5, z: -5.0 })
        );
        assert_eq!(
            visualComponent::get(2),
            Some(crate::coreSystems::systems::ecs::ecsDataLayout::ecsLayout::Visual {
                r: 10,
                g: 20,
                b: 30,
            })
        );

        replace_ecs_from_json(r#"{"parts":[]}"#).unwrap();
        assert_eq!(positionComponent::get(2), None);
    }
}
