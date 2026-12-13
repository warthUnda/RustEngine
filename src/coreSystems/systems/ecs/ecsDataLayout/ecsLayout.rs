#![allow(dead_code)]

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Position {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rotation {
    pub pitch: f32,
    pub yaw: f32,
    pub roll: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Direction {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Visual {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Size {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Default for Size {
    fn default() -> Self {
        Self {
            x: 1.0,
            y: 1.0,
            z: 1.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct EcsBitfield {
    pub bits: u32,
}

impl EcsBitfield {
    pub const NONE: u32       = 0;
    pub const ACTIVE: u32     = 1 << 0;
    pub const POSITION: u32   = 1 << 1;
    pub const ROTATION: u32   = 1 << 2;
    pub const MESH: u32       = 1 << 3;
    pub const VELOCITY: u32   = 1 << 4;
    pub const RENDERABLE: u32 = 1 << 5;
    pub const COLLIDER: u32   = 1 << 6;
    pub const DIRECTION: u32   = 1 << 7;
    pub const VISUAL: u32      = 1 << 8;

    // 3-bit shape ID field (bits 9..=11, values 0..=7)
    pub const SHAPE_SHIFT: u32 = 9;
    pub const SHAPE_MASK: u32  = 0b111 << Self::SHAPE_SHIFT;

    pub const SIZE: u32       = 1 << 12;
}
