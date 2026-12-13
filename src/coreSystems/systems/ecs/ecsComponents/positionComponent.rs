#![allow(dead_code)]

use crate::coreSystems::systems::ecs::{
    ecsComponents::settingComponent,
    ecsDataLayout::ecsLayout::{EcsBitfield, Position},
    ecsStorage,
};

pub fn add(id: usize, pos: Position) {
    let mut store = ecsStorage::position.lock().unwrap();
    if let Some(slot) = store.get_mut(id) {
        *slot = pos;
        drop(store);
        settingComponent::add_flag(id, EcsBitfield::POSITION);
    }
}

pub fn remove(id: usize) {
    let mut store = ecsStorage::position.lock().unwrap();
    if let Some(slot) = store.get_mut(id) {
        *slot = Position::default();
        drop(store);
        settingComponent::remove_flag(id, EcsBitfield::POSITION);
    }
}

pub fn has(id: usize) -> bool {
    settingComponent::has_flag(id, EcsBitfield::POSITION)
}

pub fn get(id: usize) -> Option<Position> {
    if !has(id) {
        return None;
    }
    ecsStorage::position.lock().unwrap().get(id).copied()
}

pub fn set(id: usize, pos: Position) {
    add(id, pos);
}

pub fn translate(id: usize, dx: f32, dy: f32, dz: f32) {
    if !has(id) {
        return;
    }
    let mut store = ecsStorage::position.lock().unwrap();
    if let Some(pos) = store.get_mut(id) {
        pos.x += dx;
        pos.y += dy;
        pos.z += dz;
    }
}
