#![allow(non_snake_case, dead_code)]

use crate::coreSystems::systems::ecs::ecsDataLayout::ecsLayout::{
    Direction, EcsBitfield, Position, Rotation, Visual,
};

/// Bitfield describing which properties of an ECS entity/part changed on the latest frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ChangeFlags {
    pub bits: u32,
}

impl ChangeFlags {
    pub const NONE: u32 = 0;
    pub const ACTIVE: u32 = 1 << 0;
    pub const POSITION: u32 = 1 << 1;
    pub const ORIENTATION: u32 = 1 << 2;
    pub const DIRECTION: u32 = 1 << 3;
    pub const VISUAL: u32 = 1 << 4;
    pub const SHAPE: u32 = 1 << 5;
    pub const SETTING: u32 = 1 << 6;

    pub const fn new(bits: u32) -> Self {
        Self { bits }
    }

    pub const fn is_empty(self) -> bool {
        self.bits == Self::NONE
    }

    pub const fn has(self, flag: u32) -> bool {
        flag != Self::NONE && (self.bits & flag) == flag
    }

    pub const fn has_any(self, mask: u32) -> bool {
        (self.bits & mask) != Self::NONE
    }
}

/// Read-only record pairing an entity ID with its per-frame `ChangeFlags`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChangedEntry {
    pub id: usize,
    pub flags: ChangeFlags,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct EntitySnapshot {
    pub setting: EcsBitfield,
    pub position: Position,
    pub orientation: Rotation,
    pub direction: Direction,
    pub visual: Visual,
}

fn component_changed<T: PartialEq>(
    prev_bits: u32,
    curr_bits: u32,
    flag: u32,
    prev_val: T,
    curr_val: T,
) -> bool {
    let had = (prev_bits & flag) != 0;
    let has = (curr_bits & flag) != 0;
    had != has || (has && prev_val != curr_val)
}

/// Computes which ECS properties changed between `prev` and `curr` for a single entity slot.
pub(crate) fn diff_snapshots(prev: &EntitySnapshot, curr: &EntitySnapshot) -> ChangeFlags {
    let prev_bits = prev.setting.bits;
    let curr_bits = curr.setting.bits;
    if prev_bits == 0 && curr_bits == 0 {
        return ChangeFlags::default();
    }

    let mut bits = ChangeFlags::NONE;
    if (prev_bits & EcsBitfield::ACTIVE) != (curr_bits & EcsBitfield::ACTIVE) {
        bits |= ChangeFlags::ACTIVE;
    }
    if (prev_bits & EcsBitfield::SHAPE_MASK) != (curr_bits & EcsBitfield::SHAPE_MASK) {
        bits |= ChangeFlags::SHAPE;
    }
    if prev_bits != curr_bits {
        bits |= ChangeFlags::SETTING;
    }
    if component_changed(
        prev_bits,
        curr_bits,
        EcsBitfield::POSITION,
        prev.position,
        curr.position,
    ) {
        bits |= ChangeFlags::POSITION;
    }
    if component_changed(
        prev_bits,
        curr_bits,
        EcsBitfield::ROTATION,
        prev.orientation,
        curr.orientation,
    ) {
        bits |= ChangeFlags::ORIENTATION;
    }
    if component_changed(
        prev_bits,
        curr_bits,
        EcsBitfield::DIRECTION,
        prev.direction,
        curr.direction,
    ) {
        bits |= ChangeFlags::DIRECTION;
    }
    if component_changed(
        prev_bits,
        curr_bits,
        EcsBitfield::VISUAL,
        prev.visual,
        curr.visual,
    ) {
        bits |= ChangeFlags::VISUAL;
    }

    ChangeFlags::new(bits)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inactive_slots_ignore_stale_component_data() {
        let prev = EntitySnapshot::default();
        let curr = EntitySnapshot {
            setting: EcsBitfield::default(),
            position: Position {
                x: 9.0,
                y: 8.0,
                z: 7.0,
            },
            ..Default::default()
        };
        assert!(diff_snapshots(&prev, &curr).is_empty());
    }

    #[test]
    fn diff_detects_individual_component_and_shape_changes() {
        let base_setting = EcsBitfield {
            bits: EcsBitfield::ACTIVE | EcsBitfield::POSITION | EcsBitfield::VISUAL,
        };
        let prev = EntitySnapshot {
            setting: base_setting,
            position: Position {
                x: 1.0,
                y: 2.0,
                z: -3.0,
            },
            visual: Visual {
                r: 10,
                g: 20,
                b: 30,
            },
            ..Default::default()
        };
        let mut curr = prev;
        curr.position.x = 4.0;
        curr.setting.bits |= 3 << EcsBitfield::SHAPE_SHIFT;

        let flags = diff_snapshots(&prev, &curr);
        assert!(flags.has(ChangeFlags::POSITION));
        assert!(flags.has(ChangeFlags::SHAPE));
        assert!(flags.has(ChangeFlags::SETTING));
        assert!(!flags.has(ChangeFlags::VISUAL));
        assert!(!flags.has(ChangeFlags::ACTIVE));
    }
}
