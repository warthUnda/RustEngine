#![allow(dead_code)]

use crate::{
    coreSystems::{
        model::verticeInfo::{
            SHAPE_CUBE, SHAPE_PLANE, SHAPE_SPHERE, SHAPE_TRIANGLE, SHAPE_TRIANGLE_2,
        },
        systems::ecs::ecsDataLayout::ecsLayout::{
            Direction, EcsBitfield, Position, Rotation, Size, Visual,
        },
    },
    editor::gui::crossBuild::jsonParser::{JsonValue, parse_json},
};

pub struct ParsedEcsPart {
    pub id: usize,
    pub position: Position,
    pub orientation: Rotation,
    pub direction: Direction,
    pub visual: Visual,
    pub size: Size,
    pub bits: u32,
}

fn parse_triple(val: &JsonValue, keys: (&str, &str, &str)) -> Option<[f32; 3]> {
    if let Some(arr) = val.as_array()
        && arr.len() >= 3
    {
        return Some([arr[0].as_f32()?, arr[1].as_f32()?, arr[2].as_f32()?]);
    }
    if val.as_object().is_some() {
        return Some([
            val.get_ci(keys.0).and_then(JsonValue::as_f32).unwrap_or(0.0),
            val.get_ci(keys.1).and_then(JsonValue::as_f32).unwrap_or(0.0),
            val.get_ci(keys.2).and_then(JsonValue::as_f32).unwrap_or(0.0),
        ]);
    }
    None
}

fn parse_shape(val: Option<&JsonValue>) -> u32 {
    let Some(name) = val.and_then(JsonValue::as_str) else {
        return SHAPE_CUBE;
    };
    match name {
        "cube" => SHAPE_CUBE,
        "plane" => SHAPE_PLANE,
        "triangle" => SHAPE_TRIANGLE,
        "sphere" => SHAPE_SPHERE,
        "triangle2" => SHAPE_TRIANGLE_2,
        _ => SHAPE_CUBE,
    }
}

fn parse_part(obj: &JsonValue, fallback_id: usize) -> Result<ParsedEcsPart, String> {
    if obj.as_object().is_none() {
        return Err("Each entry in \"parts\" must be an object".to_string());
    }

    let id = obj
        .get_ci("id")
        .and_then(JsonValue::as_u64)
        .map(|v| v as usize)
        .unwrap_or(fallback_id);

    let mut bits = EcsBitfield::NONE;
    if obj.get_ci("active").and_then(JsonValue::as_bool).unwrap_or(true) {
        bits |= EcsBitfield::ACTIVE;
    }
    if obj.get_ci("renderable").and_then(JsonValue::as_bool).unwrap_or(true) {
        bits |= EcsBitfield::RENDERABLE;
    }

    let shape_id = parse_shape(obj.get_ci("shape"));
    bits |= (shape_id & 0b111) << EcsBitfield::SHAPE_SHIFT;

    let position = if let Some([x, y, z]) = obj
        .get_ci("position")
        .and_then(|v| parse_triple(v, ("x", "y", "z")))
    {
        bits |= EcsBitfield::POSITION;
        Position { x, y, z }
    } else {
        Position::default()
    };

    let orientation = if let Some([pitch, yaw, roll]) = obj
        .get_ci("orientation")
        .and_then(|v| parse_triple(v, ("pitch", "yaw", "roll")))
    {
        bits |= EcsBitfield::ROTATION;
        Rotation { pitch, yaw, roll }
    } else {
        Rotation::default()
    };

    let direction = if let Some([x, y, z]) = obj
        .get_ci("direction")
        .and_then(|v| parse_triple(v, ("x", "y", "z")))
    {
        bits |= EcsBitfield::DIRECTION;
        Direction { x, y, z }
    } else {
        Direction::default()
    };

    let visual = if let Some([r, g, b]) = obj
        .get_ci("visual")
        .or_else(|| obj.get_ci("color"))
        .and_then(|v| parse_triple(v, ("r", "g", "b")))
    {
        bits |= EcsBitfield::VISUAL;
        Visual {
            r: r.round().clamp(0.0, 255.0) as u8,
            g: g.round().clamp(0.0, 255.0) as u8,
            b: b.round().clamp(0.0, 255.0) as u8,
        }
    } else {
        Visual::default()
    };

    let size = if let Some([x, y, z]) = obj
        .get_ci("size")
        .and_then(|v| parse_triple(v, ("x", "y", "z")))
    {
        bits |= EcsBitfield::SIZE;
        Size { x, y, z }
    } else {
        Size::default()
    };

    Ok(ParsedEcsPart {
        id,
        position,
        orientation,
        direction,
        visual,
        size,
        bits,
    })
}

/// Parses the `{ "parts": [ ... ] }` JSON schema into ECS part records.
pub fn parse_parts_schema(raw_json: &str) -> Result<Vec<ParsedEcsPart>, String> {
    let root = parse_json(raw_json)?;
    let parts = root
        .get_ci("parts")
        .and_then(JsonValue::as_array)
        .ok_or_else(|| "Expected root object with \"parts\" array".to_string())?;

    parts
        .iter()
        .enumerate()
        .map(|(idx, item)| parse_part(item, idx))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_exact_parts_schema_with_object_and_array_variants() {
        let json = r#"{
          "parts": [
            {
              "id": 0,
              "shape": "cube",
              "active": true,
              "renderable": true,
              "position": { "x": -0.7, "y": 0.0, "z": -3.2 },
              "orientation": { "pitch": 0.0, "yaw": 0.0, "roll": 0.0 },
              "direction": { "x": 0.0, "y": 0.0, "z": 0.0 },
              "visual": { "r": 255, "g": 96, "b": 96 }
            },
            {
              "id": 1,
              "shape": "sphere",
              "position": [0.9, 0.0, -3.2],
              "color": [200, 120, 255]
            }
          ]
        }"#;

        let parsed = parse_parts_schema(json).expect("valid parts schema");
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].id, 0);
        assert_eq!(parsed[0].position, Position { x: -0.7, y: 0.0, z: -3.2 });
        assert_eq!(parsed[0].visual, Visual { r: 255, g: 96, b: 96 });
        assert_eq!(
            (parsed[0].bits & EcsBitfield::SHAPE_MASK) >> EcsBitfield::SHAPE_SHIFT,
            SHAPE_CUBE
        );

        assert_eq!(parsed[1].id, 1);
        assert_eq!(parsed[1].position, Position { x: 0.9, y: 0.0, z: -3.2 });
        assert_eq!(parsed[1].visual, Visual { r: 200, g: 120, b: 255 });
        assert_eq!(
            (parsed[1].bits & EcsBitfield::SHAPE_MASK) >> EcsBitfield::SHAPE_SHIFT,
            SHAPE_SPHERE
        );
    }

    #[test]
    fn parses_size_as_object_array_or_unit_default() {
        use crate::coreSystems::systems::ecs::ecsDataLayout::ecsLayout::Size;

        let json = r#"{
          "parts": [
            { "id": 0, "size": { "x": 2.0, "y": 3.0, "z": 4.0 } },
            { "id": 1, "size": [1.5, 2.5, 3.5] },
            { "id": 2 }
          ]
        }"#;

        let parsed = parse_parts_schema(json).expect("valid parts schema with size");
        assert_eq!(parsed[0].size, Size { x: 2.0, y: 3.0, z: 4.0 });
        assert_ne!(parsed[0].bits & EcsBitfield::SIZE, 0);

        assert_eq!(parsed[1].size, Size { x: 1.5, y: 2.5, z: 3.5 });
        assert_ne!(parsed[1].bits & EcsBitfield::SIZE, 0);

        assert_eq!(parsed[2].size, Size { x: 1.0, y: 1.0, z: 1.0 });
        assert_eq!(parsed[2].bits & EcsBitfield::SIZE, 0);
    }
}
