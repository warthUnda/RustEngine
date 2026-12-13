#![allow(non_snake_case, dead_code)]

use std::sync::LazyLock;

use crate::coreSystems::{
    model::verticeInfo::verticeData::{
        getCubeVertice, getPlaneVertice, getSphereVertice, getTriangleVertice, VerticeData,
    },
    systems::ecs::ecsComponents::settingComponent,
};

pub const SHAPE_CUBE: u32 = 0;
pub const SHAPE_PLANE: u32 = 1;
pub const SHAPE_TRIANGLE: u32 = 2;
pub const SHAPE_SPHERE: u32 = 3;
pub const SHAPE_TRIANGLE_2: u32 = 4;

/// Singleton table mapping 3-bit shape IDs to their mesh vertex data:
/// 0 = cube, 1 = plane, 2 = triangle, 3 = sphere, 4 = triangle.
pub static SHAPES: LazyLock<[VerticeData; 5]> = LazyLock::new(|| {
    [
        getCubeVertice(),
        getPlaneVertice(),
        getTriangleVertice(),
        getSphereVertice(),
        getTriangleVertice(),
    ]
});

/// Returns the `VerticeData` for a shape ID (`0..=4`).
pub fn getShape(shape_id: u32) -> Option<&'static VerticeData> {
    SHAPES.get(shape_id as usize)
}

/// Reads the 3-bit shape ID from `settingComponent` for `entity_id` and returns its `VerticeData`.
pub fn getEntityShape(entity_id: usize) -> Option<&'static VerticeData> {
    let shape_id = settingComponent::get_shape(entity_id)?;
    getShape(shape_id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coreSystems::systems::ecs::ecsDataLayout::ecsLayout::EcsBitfield;

    #[test]
    fn shape_lookup_and_setting_bits_work_together() {
        let _guard = crate::coreSystems::systems::ecs::ecsStorage::ECS_TEST_LOCK
            .lock()
            .unwrap();
        let id = 42;
        settingComponent::clear(id);
        settingComponent::add_flag(id, EcsBitfield::ACTIVE | EcsBitfield::POSITION);
        settingComponent::set_shape(id, SHAPE_SPHERE);

        assert!(settingComponent::has_flag(id, EcsBitfield::ACTIVE));
        assert!(settingComponent::has_flag(id, EcsBitfield::POSITION));
        assert_eq!(settingComponent::get_shape(id), Some(SHAPE_SPHERE));
        assert_eq!(getEntityShape(id), getShape(SHAPE_SPHERE));
        assert!(getShape(SHAPE_CUBE).unwrap().indices.len() == 12);
        assert!(getShape(SHAPE_PLANE).unwrap().indices.len() == 2);
        assert!(getShape(SHAPE_TRIANGLE).unwrap().indices.len() == 1);
        assert!(!getShape(SHAPE_SPHERE).unwrap().indices.is_empty());
        assert!(getShape(SHAPE_TRIANGLE_2).unwrap().indices.len() == 1);

        settingComponent::clear(id);
    }
}
