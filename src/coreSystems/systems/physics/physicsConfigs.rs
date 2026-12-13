#![allow(dead_code)]

/// Character movement speed in world units per second.
pub const PLAYER_SPEED: f32 = 25.0;

/// Number of horizontal rays fired in a full 360-degree ring per body part (upper and lower).
pub const HORIZONTAL_RAY_COUNT: usize = 20;

/// Maximum reach of each horizontal collision probe ray.
pub const HORIZONTAL_RAY_DISTANCE: f32 = 0.75;

/// Maximum reach of the upper (up) and lower (down) vertical probe rays.
pub const VERTICAL_RAY_DISTANCE: f32 = 0.75;

/// Vertical offset from the character center to the upper body ray origin.
pub const UPPER_PART_OFFSET_Y: f32 = 0.5;

/// Vertical offset from the character center to the lower body ray origin.
pub const LOWER_PART_OFFSET_Y: f32 = -0.5;

/// Multiplier applied when sliding along/around obstacles based on missed horizontal rays.
pub const SLIDE_STRENGTH: f32 = 1.0;
