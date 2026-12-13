#![allow(dead_code, non_upper_case_globals)]

use std::sync::{LazyLock, Mutex};

use crate::coreSystems::systems::ecs::{
    ecsConfigs::MAX_ENTITIES,
    ecsDataLayout::ecsLayout::{Direction, EcsBitfield, Position, Rotation, Size, Visual},
};

pub static position: LazyLock<Mutex<Vec<Position>>> =
    LazyLock::new(|| Mutex::new(vec![Position::default(); MAX_ENTITIES]));

pub static orientation: LazyLock<Mutex<Vec<Rotation>>> =
    LazyLock::new(|| Mutex::new(vec![Rotation::default(); MAX_ENTITIES]));

pub static direction: LazyLock<Mutex<Vec<Direction>>> =
    LazyLock::new(|| Mutex::new(vec![Direction::default(); MAX_ENTITIES]));

pub static visual: LazyLock<Mutex<Vec<Visual>>> =
    LazyLock::new(|| Mutex::new(vec![Visual::default(); MAX_ENTITIES]));

pub static size: LazyLock<Mutex<Vec<Size>>> =
    LazyLock::new(|| Mutex::new(vec![Size::default(); MAX_ENTITIES]));

pub static setting: LazyLock<Mutex<Vec<EcsBitfield>>> =
    LazyLock::new(|| Mutex::new(vec![EcsBitfield::default(); MAX_ENTITIES]));

#[cfg(test)]
pub static ECS_TEST_LOCK: Mutex<()> = Mutex::new(());
