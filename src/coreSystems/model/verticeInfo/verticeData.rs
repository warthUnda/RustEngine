#![allow(non_snake_case, dead_code)]

use crate::coreSystems::model::Geometry::{vec3, Triangle};

/// Holds reusable vertex positions, triangle index triplets (CCW front-facing), and a default color.
#[derive(Debug, Clone, PartialEq)]
pub struct VerticeData {
    pub vertices: Vec<vec3>,
    pub indices: Vec<[usize; 3]>,
    pub color: u32,
}

impl VerticeData {
    pub fn new(vertices: Vec<vec3>, indices: Vec<[usize; 3]>, color: u32) -> Self {
        Self {
            vertices,
            indices,
            color,
        }
    }

    /// Converts this mesh into world-space `Triangle`s using its raw vertex positions.
    pub fn to_triangles(&self) -> Vec<Triangle> {
        self.to_triangles_at(vec3::default(), 1.0)
    }

    /// Converts this mesh into `Triangle`s scaled by `scale` and translated by `offset`.
    pub fn to_triangles_at(&self, offset: vec3, scale: f32) -> Vec<Triangle> {
        self.indices
            .iter()
            .filter_map(|&[i0, i1, i2]| {
                let a = self.vertices.get(i0)?.scale(scale).add(offset);
                let b = self.vertices.get(i1)?.scale(scale).add(offset);
                let c = self.vertices.get(i2)?.scale(scale).add(offset);
                Some(Triangle::new(a, b, c, self.color))
            })
            .collect()
    }
}

/// Returns unit cube vertex data centered at the origin (`[-0.5, 0.5]` on each axis).
pub fn getCubeVertice() -> VerticeData {
    let vertices = vec![
        vec3::new(-0.5, 0.5, 0.5),  // 0: front-top-left
        vec3::new(-0.5, -0.5, 0.5), // 1: front-bottom-left
        vec3::new(0.5, -0.5, 0.5),  // 2: front-bottom-right
        vec3::new(0.5, 0.5, 0.5),   // 3: front-top-right
        vec3::new(-0.5, 0.5, -0.5), // 4: back-top-left
        vec3::new(-0.5, -0.5, -0.5),// 5: back-bottom-left
        vec3::new(0.5, -0.5, -0.5), // 6: back-bottom-right
        vec3::new(0.5, 0.5, -0.5),  // 7: back-top-right
    ];

    let indices = vec![
        // Front (+Z)
        [0, 1, 2],
        [0, 2, 3],
        // Back (-Z)
        [7, 6, 5],
        [7, 5, 4],
        // Right (+X)
        [3, 2, 6],
        [3, 6, 7],
        // Left (-X)
        [4, 5, 1],
        [4, 1, 0],
        // Top (+Y)
        [4, 0, 3],
        [4, 3, 7],
        // Bottom (-Y)
        [1, 5, 6],
        [1, 6, 2],
    ];

    VerticeData::new(vertices, indices, 0x00FF_6060)
}

/// Returns a 4-sided pyramid centered around the origin.
pub fn getPyramidVertice() -> VerticeData {
    let vertices = vec![
        vec3::new(0.0, 0.5, 0.0),   // 0: apex
        vec3::new(-0.5, -0.5, 0.5), // 1: front-left
        vec3::new(0.5, -0.5, 0.5),  // 2: front-right
        vec3::new(0.5, -0.5, -0.5), // 3: back-right
        vec3::new(-0.5, -0.5, -0.5),// 4: back-left
    ];

    let indices = vec![
        [0, 1, 2], // Front
        [0, 2, 3], // Right
        [0, 3, 4], // Back
        [0, 4, 1], // Left
        [1, 4, 3], // Bottom 1
        [1, 3, 2], // Bottom 2
    ];

    VerticeData::new(vertices, indices, 0x00F5_C842)
}

/// Returns a unit quad/plane on the XY plane facing `+Z`.
pub fn getPlaneVertice() -> VerticeData {
    let vertices = vec![
        vec3::new(-0.5, 0.5, 0.0),  // 0: top-left
        vec3::new(-0.5, -0.5, 0.0), // 1: bottom-left
        vec3::new(0.5, -0.5, 0.0),  // 2: bottom-right
        vec3::new(0.5, 0.5, 0.0),   // 3: top-right
    ];

    let indices = vec![[0, 1, 2], [0, 2, 3]];

    VerticeData::new(vertices, indices, 0x0060_A8FF)
}

/// Returns a single triangle on the XY plane facing `+Z`.
pub fn getTriangleVertice() -> VerticeData {
    let vertices = vec![
        vec3::new(0.0, 0.5, 0.0),   // 0: top
        vec3::new(-0.5, -0.5, 0.0), // 1: bottom-left
        vec3::new(0.5, -0.5, 0.0),  // 2: bottom-right
    ];

    let indices = vec![[0, 1, 2]];

    VerticeData::new(vertices, indices, 0x0060_E080)
}

/// Returns a UV sphere centered at the origin with radius `0.5`.
pub fn getSphereVertice() -> VerticeData {
    let stacks: usize = 8;
    let slices: usize = 12;
    let radius = 0.5_f32;

    let mut vertices = Vec::with_capacity((stacks + 1) * (slices + 1));
    for i in 0..=stacks {
        let phi = std::f32::consts::PI * (i as f32 / stacks as f32);
        let y = radius * phi.cos();
        let ring_r = radius * phi.sin();

        for j in 0..=slices {
            let theta = std::f32::consts::TAU * (j as f32 / slices as f32);
            let x = ring_r * theta.sin();
            let z = ring_r * theta.cos();
            vertices.push(vec3::new(x, y, z));
        }
    }

    let stride = slices + 1;
    let mut indices = Vec::with_capacity(stacks * slices * 2);
    for i in 0..stacks {
        for j in 0..slices {
            let tl = i * stride + j;
            let bl = (i + 1) * stride + j;
            let br = bl + 1;
            let tr = tl + 1;

            if i != 0 {
                indices.push([tl, bl, br]);
            }
            if i != stacks - 1 {
                indices.push([tl, br, tr]);
            }
        }
    }

    VerticeData::new(vertices, indices, 0x00C8_78FF)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coreSystems::model::Geometry::{Triangle as ModelTriangle, vec3 as ModelVec3};

    #[test]
    fn cube_vertice_data_is_valid_and_converts_to_triangles() {
        let cube = getCubeVertice();
        assert_eq!(cube.vertices.len(), 8);
        assert_eq!(cube.indices.len(), 12);

        let tris = cube.to_triangles_at(ModelVec3::new(0.0, 0.0, -3.0), 2.0);
        assert_eq!(tris.len(), 12);
        let sample: ModelTriangle = tris[0];
        assert_eq!(sample.color, cube.color);
    }

    #[test]
    fn all_primitives_have_in_bounds_indices() {
        for mesh in [
            getCubeVertice(),
            getPyramidVertice(),
            getPlaneVertice(),
            getTriangleVertice(),
        ] {
            for [a, b, c] in &mesh.indices {
                assert!(*a < mesh.vertices.len());
                assert!(*b < mesh.vertices.len());
                assert!(*c < mesh.vertices.len());
            }
            assert_eq!(mesh.to_triangles().len(), mesh.indices.len());
        }
    }
}
