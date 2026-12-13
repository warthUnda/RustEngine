#![allow(dead_code)]

use crate::{
    coreSystems::systems::ecs::{
        ecsComponents::{
            directionComponent, orientationComponent, positionComponent, settingComponent,
            sizeComponent, visualComponent,
        },
        ecsConfigs::MAX_ENTITIES,
        ecsDataLayout::ecsLayout::{EcsBitfield, Size},
        ecsStorage,
    },
    editor::levelData::levelStorage,
};

/// Clears all entity bitfields in `ecsStorage` so stale entities are not rendered.
pub fn clear_ecs() {
    let mut settings = ecsStorage::setting.lock().unwrap();
    let mut sizes = ecsStorage::size.lock().unwrap();
    for slot in settings.iter_mut() {
        slot.bits = EcsBitfield::NONE;
    }
    sizes.fill(Size::default());
}

/// Copies everything currently in `levelStorage` into `ecsStorage` (entities `0..parts.len()`).
pub fn apply_level_to_ecs() -> usize {
    clear_ecs();

    let parts = levelStorage::get_parts();
    let count = parts.len().min(MAX_ENTITIES);

    for (id, part) in parts.into_iter().take(count).enumerate() {
        positionComponent::add(id, part.position);
        orientationComponent::add(id, part.orientation);
        directionComponent::add(id, part.direction);
        visualComponent::add(id, part.visual);
        sizeComponent::add(id, part.size);
        settingComponent::add_flag(id, part.flags | EcsBitfield::ACTIVE | EcsBitfield::RENDERABLE);
        settingComponent::set_shape(id, part.shape_id);
    }

    count
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        coreSystems::{
            model::verticeInfo::SHAPE_SPHERE,
            systems::ecs::ecsDataLayout::ecsLayout::{Position, Visual},
        },
        editor::levelData::levelStorage::LevelPart,
    };

    #[test]
    fn apply_level_to_ecs_populates_ecs_storage() {
        let _guard = ecsStorage::ECS_TEST_LOCK.lock().unwrap();
        levelStorage::clear();
        levelStorage::add_part(LevelPart {
            name: "Test Sphere".to_string(),
            shape_id: SHAPE_SPHERE,
            position: Position {
                x: 1.5,
                y: 2.0,
                z: -4.0,
            },
            visual: Visual {
                r: 10,
                g: 200,
                b: 50,
            },
            ..Default::default()
        });

        let applied = apply_level_to_ecs();
        assert_eq!(applied, 1);
        assert_eq!(
            positionComponent::get(0),
            Some(Position {
                x: 1.5,
                y: 2.0,
                z: -4.0
            })
        );
        assert_eq!(
            visualComponent::get(0),
            Some(Visual {
                r: 10,
                g: 200,
                b: 50
            })
        );
        assert_eq!(settingComponent::get_shape(0), Some(SHAPE_SPHERE));
        assert!(settingComponent::has_flag(0, EcsBitfield::RENDERABLE));

        levelStorage::clear();
        clear_ecs();
    }
}
