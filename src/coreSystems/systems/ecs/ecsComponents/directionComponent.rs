#![allow(dead_code)]

use crate::coreSystems::systems::ecs::{
    ecsComponents::settingComponent,
    ecsDataLayout::ecsLayout::{Direction, EcsBitfield},
    ecsStorage,
};

pub fn add(id: usize, dir: Direction) {
    let mut store = ecsStorage::direction.lock().unwrap();
    if let Some(slot) = store.get_mut(id) {
        *slot = dir;
        drop(store);
        settingComponent::add_flag(id, EcsBitfield::DIRECTION);
    }
}

pub fn remove(id: usize) {
    let mut store = ecsStorage::direction.lock().unwrap();
    if let Some(slot) = store.get_mut(id) {
        *slot = Direction::default();
        drop(store);
        settingComponent::remove_flag(id, EcsBitfield::DIRECTION);
    }
}

pub fn has(id: usize) -> bool {
    settingComponent::has_flag(id, EcsBitfield::DIRECTION)
}

pub fn get(id: usize) -> Option<Direction> {
    if !has(id) {
        return None;
    }
    ecsStorage::direction.lock().unwrap().get(id).copied()
}

pub fn set(id: usize, dir: Direction) {
    add(id, dir);
}
