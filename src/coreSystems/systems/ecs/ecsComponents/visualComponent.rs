#![allow(dead_code)]

use crate::coreSystems::systems::ecs::{
    ecsComponents::settingComponent,
    ecsDataLayout::ecsLayout::{EcsBitfield, Visual},
    ecsStorage,
};

pub fn add(id: usize, vis: Visual) {
    let mut store = ecsStorage::visual.lock().unwrap();
    if let Some(slot) = store.get_mut(id) {
        *slot = vis;
        drop(store);
        settingComponent::add_flag(id, EcsBitfield::VISUAL);
    }
}

pub fn remove(id: usize) {
    let mut store = ecsStorage::visual.lock().unwrap();
    if let Some(slot) = store.get_mut(id) {
        *slot = Visual::default();
        drop(store);
        settingComponent::remove_flag(id, EcsBitfield::VISUAL);
    }
}

pub fn has(id: usize) -> bool {
    settingComponent::has_flag(id, EcsBitfield::VISUAL)
}

pub fn get(id: usize) -> Option<Visual> {
    if !has(id) {
        return None;
    }
    ecsStorage::visual.lock().unwrap().get(id).copied()
}

pub fn set(id: usize, vis: Visual) {
    add(id, vis);
}

pub fn set_rgb(id: usize, r: u8, g: u8, b: u8) {
    add(id, Visual { r, g, b });
}
