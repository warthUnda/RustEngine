#![allow(dead_code)]

use crate::coreSystems::systems::ecs::{
    ecsComponents::settingComponent,
    ecsDataLayout::ecsLayout::{EcsBitfield, Size},
    ecsStorage,
};

pub fn add(id: usize, size: Size) {
    let mut store = ecsStorage::size.lock().unwrap();
    if let Some(slot) = store.get_mut(id) {
        *slot = size;
        drop(store);
        settingComponent::add_flag(id, EcsBitfield::SIZE);
    }
}

pub fn remove(id: usize) {
    let mut store = ecsStorage::size.lock().unwrap();
    if let Some(slot) = store.get_mut(id) {
        *slot = Size::default();
        drop(store);
        settingComponent::remove_flag(id, EcsBitfield::SIZE);
    }
}

pub fn has(id: usize) -> bool {
    settingComponent::has_flag(id, EcsBitfield::SIZE)
}

pub fn get(id: usize) -> Option<Size> {
    if !has(id) {
        return None;
    }
    ecsStorage::size.lock().unwrap().get(id).copied()
}

pub fn set(id: usize, size: Size) {
    add(id, size);
}
