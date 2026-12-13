#![allow(dead_code)]

use crate::coreSystems::systems::ecs::{
    ecsDataLayout::ecsLayout::EcsBitfield,
    ecsStorage,
};

pub fn get(id: usize) -> Option<EcsBitfield> {
    ecsStorage::setting.lock().unwrap().get(id).copied()
}

pub fn set(id: usize, bits: u32) {
    let mut store = ecsStorage::setting.lock().unwrap();
    if let Some(slot) = store.get_mut(id) {
        slot.bits = bits;
    }
}

pub fn clear(id: usize) {
    set(id, EcsBitfield::NONE);
}

pub fn has_flag(id: usize, flag: u32) -> bool {
    get(id).is_some_and(|s| (s.bits & flag) == flag)
}

pub fn add_flag(id: usize, flag: u32) {
    let mut store = ecsStorage::setting.lock().unwrap();
    if let Some(slot) = store.get_mut(id) {
        slot.bits |= flag;
    }
}

pub fn remove_flag(id: usize, flag: u32) {
    let mut store = ecsStorage::setting.lock().unwrap();
    if let Some(slot) = store.get_mut(id) {
        slot.bits &= !flag;
    }
}

pub fn set_shape(id: usize, shape_id: u32) {
    let mut store = ecsStorage::setting.lock().unwrap();
    if let Some(slot) = store.get_mut(id) {
        slot.bits = (slot.bits & !EcsBitfield::SHAPE_MASK)
            | ((shape_id & 0b111) << EcsBitfield::SHAPE_SHIFT);
    }
}

pub fn get_shape(id: usize) -> Option<u32> {
    get(id).map(|s| (s.bits & EcsBitfield::SHAPE_MASK) >> EcsBitfield::SHAPE_SHIFT)
}
