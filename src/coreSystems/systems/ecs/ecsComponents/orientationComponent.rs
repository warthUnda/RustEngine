#![allow(dead_code)]

use crate::coreSystems::systems::ecs::{
    ecsComponents::settingComponent,
    ecsDataLayout::ecsLayout::{EcsBitfield, Rotation},
    ecsStorage,
};

pub fn add(id: usize, rot: Rotation) {
    let mut store = ecsStorage::orientation.lock().unwrap();
    if let Some(slot) = store.get_mut(id) {
        *slot = rot;
        drop(store);
        settingComponent::add_flag(id, EcsBitfield::ROTATION);
    }
}

pub fn remove(id: usize) {
    let mut store = ecsStorage::orientation.lock().unwrap();
    if let Some(slot) = store.get_mut(id) {
        *slot = Rotation::default();
        drop(store);
        settingComponent::remove_flag(id, EcsBitfield::ROTATION);
    }
}

pub fn has(id: usize) -> bool {
    settingComponent::has_flag(id, EcsBitfield::ROTATION)
}

pub fn get(id: usize) -> Option<Rotation> {
    if !has(id) {
        return None;
    }
    ecsStorage::orientation.lock().unwrap().get(id).copied()
}

pub fn set(id: usize, rot: Rotation) {
    add(id, rot);
}

pub fn rotate(id: usize, dpitch: f32, dyaw: f32, droll: f32) {
    if !has(id) {
        return;
    }
    let mut store = ecsStorage::orientation.lock().unwrap();
    if let Some(rot) = store.get_mut(id) {
        rot.pitch += dpitch;
        rot.yaw += dyaw;
        rot.roll += droll;
    }
}
