//! Collects per-entity GPU draw instances from `ecsStorage`.
//!
//! Instead of transforming every triangle vertex on the CPU each frame, we only
//! build one `Mat4` model matrix and one RGB color per `RENDERABLE` ECS entity.
//! The GPU then transforms the cached shape vertices in parallel in the vertex shader.

use crate::coreSystems::{
    model::{Geometry::vec3, verticeInfo},
    systems::{
        ecs::{
            ecsDataLayout::ecsLayout::{EcsBitfield, Rotation, Size},
            ecsStorage,
        },
        renderer::math::MatrixMath::Mat4,
    },
};

/// Everything the GPU needs to draw one ECS entity using a cached shape `GpuMesh`.
#[derive(Debug, Clone, Copy)]
pub struct RenderInstance {
    pub shape_id: usize,
    pub model: Mat4,
    pub color: [f32; 3],
    pub tri_count: usize,
}

/// Converts a packed `0x00RRGGBB` fallback mesh color into normalized `[r, g, b]` floats.
fn rgb_u32_to_f32(rgb: u32) -> [f32; 3] {
    [
        ((rgb >> 16) & 0xFF) as f32 / 255.0,
        ((rgb >> 8) & 0xFF) as f32 / 255.0,
        (rgb & 0xFF) as f32 / 255.0,
    ]
}

/// Clears `out` and fills it with one `RenderInstance` per `RENDERABLE` ECS entity.
/// Returns the total number of triangles that will be submitted to the GPU.
pub fn collect_render_instances_into(out: &mut Vec<RenderInstance>) -> usize {
    out.clear();
    let mut total_tris = 0;

    // Canonical lock order: setting -> position -> orientation -> visual -> size.
    let settings = ecsStorage::setting.lock().unwrap();
    let positions = ecsStorage::position.lock().unwrap();
    let orientations = ecsStorage::orientation.lock().unwrap();
    let visuals = ecsStorage::visual.lock().unwrap();
    let sizes = ecsStorage::size.lock().unwrap();

    for (id, setting) in settings.iter().enumerate() {
        let bits = setting.bits;
        if (bits & EcsBitfield::RENDERABLE) == 0 {
            continue;
        }

        let shape_id = (bits & EcsBitfield::SHAPE_MASK) >> EcsBitfield::SHAPE_SHIFT;
        let Some(mesh) = verticeInfo::getShape(shape_id) else {
            continue;
        };

        let position = if (bits & EcsBitfield::POSITION) != 0 {
            let p = positions[id];
            vec3::new(p.x, p.y, p.z)
        } else {
            vec3::default()
        };
        let rotation = if (bits & EcsBitfield::ROTATION) != 0 {
            orientations[id]
        } else {
            Rotation::default()
        };
        let size = if (bits & EcsBitfield::SIZE) != 0 {
            sizes[id]
        } else {
            Size::default()
        };
        let color = if (bits & EcsBitfield::VISUAL) != 0 {
            let v = visuals[id];
            [v.r as f32 / 255.0, v.g as f32 / 255.0, v.b as f32 / 255.0]
        } else {
            rgb_u32_to_f32(mesh.color)
        };

        let tri_count = mesh.indices.len();
        total_tris += tri_count;
        out.push(RenderInstance {
            shape_id: shape_id as usize,
            model: Mat4::model(position, rotation, size),
            color,
            tri_count,
        });
    }

    total_tris
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coreSystems::{
        model::{Geometry::vec3, verticeInfo::SHAPE_CUBE},
        systems::ecs::{
            ecsComponents::{positionComponent, settingComponent, sizeComponent, visualComponent},
            ecsDataLayout::ecsLayout::{EcsBitfield, Position, Size},
            ecsStorage::ECS_TEST_LOCK,
        },
    };

    #[test]
    fn collects_renderable_ecs_entities_with_transform_and_color() {
        let _guard = ECS_TEST_LOCK.lock().unwrap();
        let id = 150;
        positionComponent::add(id, Position { x: 1.0, y: 2.0, z: -5.0 });
        sizeComponent::add(id, Size { x: 2.0, y: 2.0, z: 2.0 });
        visualComponent::set_rgb(id, 255, 128, 0);
        settingComponent::add_flag(id, EcsBitfield::ACTIVE | EcsBitfield::RENDERABLE);
        settingComponent::set_shape(id, SHAPE_CUBE);

        let mut instances = Vec::new();
        let total_tris = collect_render_instances_into(&mut instances);

        let inst = instances
            .iter()
            .find(|i| i.shape_id == SHAPE_CUBE as usize && (i.color[0] - 1.0).abs() < 1e-4)
            .expect("expected cube render instance");
        assert_eq!(inst.tri_count, 12);
        assert!(total_tris >= 12);

        let origin_world = inst.model.transform_point(vec3::new(0.0, 0.0, 0.0));
        assert!((origin_world[0] - 1.0).abs() < 1e-5);
        assert!((origin_world[1] - 2.0).abs() < 1e-5);
        assert!((origin_world[2] - -5.0).abs() < 1e-5);

        positionComponent::remove(id);
        sizeComponent::remove(id);
        visualComponent::remove(id);
        settingComponent::clear(id);
    }
}
