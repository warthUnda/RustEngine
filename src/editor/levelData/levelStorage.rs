#![allow(dead_code)]

use std::sync::{LazyLock, Mutex};

use crate::coreSystems::{
    model::verticeInfo::{SHAPE_CUBE, SHAPE_SPHERE},
    systems::ecs::ecsDataLayout::ecsLayout::{
        Direction, EcsBitfield, Position, Rotation, Size, Visual,
    },
};

#[derive(Debug, Clone, PartialEq)]
pub struct LevelPart {
    pub name: String,
    pub shape_id: u32,
    pub position: Position,
    pub orientation: Rotation,
    pub direction: Direction,
    pub visual: Visual,
    pub size: Size,
    pub flags: u32,
}

impl Default for LevelPart {
    fn default() -> Self {
        Self {
            name: "Part".to_string(),
            shape_id: SHAPE_CUBE,
            position: Position {
                x: 0.0,
                y: 0.0,
                z: -3.2,
            },
            orientation: Rotation::default(),
            direction: Direction::default(),
            visual: Visual {
                r: 255,
                g: 96,
                b: 96,
            },
            size: Size::default(),
            flags: EcsBitfield::ACTIVE | EcsBitfield::RENDERABLE,
        }
    }
}

pub static LEVEL_PARTS: LazyLock<Mutex<Vec<LevelPart>>> = LazyLock::new(|| Mutex::new(Vec::new()));

pub fn add_part(part: LevelPart) -> usize {
    let mut parts = LEVEL_PARTS.lock().unwrap();
    parts.push(part);
    parts.len() - 1
}

pub fn remove_part(index: usize) -> bool {
    let mut parts = LEVEL_PARTS.lock().unwrap();
    if index < parts.len() {
        parts.remove(index);
        true
    } else {
        false
    }
}

pub fn update_part(index: usize, part: LevelPart) -> bool {
    let mut parts = LEVEL_PARTS.lock().unwrap();
    if let Some(slot) = parts.get_mut(index) {
        *slot = part;
        true
    } else {
        false
    }
}

pub fn get_part(index: usize) -> Option<LevelPart> {
    LEVEL_PARTS.lock().unwrap().get(index).cloned()
}

pub fn get_parts() -> Vec<LevelPart> {
    LEVEL_PARTS.lock().unwrap().clone()
}

pub fn len() -> usize {
    LEVEL_PARTS.lock().unwrap().len()
}

pub fn clear() {
    LEVEL_PARTS.lock().unwrap().clear();
}

/// Atomically replaces all level parts (e.g., when a Roblox Studio build arrives on port 8080).
pub fn replace_all(new_parts: Vec<LevelPart>) {
    *LEVEL_PARTS.lock().unwrap() = new_parts;
}

/// Seeds a starter level if `LEVEL_PARTS` is currently empty.
pub fn init_default_level() {
    let mut parts = LEVEL_PARTS.lock().unwrap();
    if !parts.is_empty() {
        return;
    }

    parts.push(LevelPart {
        name: "Starter Cube".to_string(),
        shape_id: SHAPE_CUBE,
        position: Position {
            x: -0.7,
            y: 0.0,
            z: -3.2,
        },
        visual: Visual {
            r: 255,
            g: 96,
            b: 96,
        },
        ..Default::default()
    });

    parts.push(LevelPart {
        name: "Starter Sphere".to_string(),
        shape_id: SHAPE_SPHERE,
        position: Position {
            x: 0.9,
            y: 0.0,
            z: -3.2,
        },
        visual: Visual {
            r: 200,
            g: 120,
            b: 255,
        },
        ..Default::default()
    });
}
