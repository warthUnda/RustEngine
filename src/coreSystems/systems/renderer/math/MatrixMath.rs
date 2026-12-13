//! 4x4 column-major matrix math for OpenGL (`glow`).
//!
//! OpenGL expects matrices in **column-major** order:
//!   index = col * 4 + row
//! So column 0 is `m[0..4]`, column 1 is `m[4..8]`, column 2 is `m[8..12]`,
//! and column 3 (translation) is `m[12..16]`.

use crate::coreSystems::{
    model::Geometry::vec3,
    systems::{
        ecs::ecsDataLayout::ecsLayout::{Rotation, Size},
        renderer::math::ProjectionMath::Camera,
    },
};

/// A 4x4 matrix stored in OpenGL column-major order (`[f32; 16]`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mat4(pub [f32; 16]);

impl Mat4 {
    /// Returns the 4x4 identity matrix (no translation, rotation, or scale).
    pub const fn identity() -> Self {
        Self([
            1.0, 0.0, 0.0, 0.0, // col 0
            0.0, 1.0, 0.0, 0.0, // col 1
            0.0, 0.0, 1.0, 0.0, // col 2
            0.0, 0.0, 0.0, 1.0, // col 3
        ])
    }

    /// Multiplies `self * rhs` (column-major).
    /// When chaining transforms (`P * V * M`), `M` is applied to the vertex first, then `V`, then `P`.
    pub fn mul(self, rhs: Self) -> Self {
        let a = &self.0;
        let b = &rhs.0;
        let mut out = [0.0_f32; 16];

        for col in 0..4 {
            let b0 = b[col * 4];
            let b1 = b[col * 4 + 1];
            let b2 = b[col * 4 + 2];
            let b3 = b[col * 4 + 3];
            for row in 0..4 {
                out[col * 4 + row] =
                    a[row] * b0 + a[4 + row] * b1 + a[8 + row] * b2 + a[12 + row] * b3;
            }
        }
        Self(out)
    }

    /// Translation matrix shifting points by `(x, y, z)`.
    pub const fn translate(x: f32, y: f32, z: f32) -> Self {
        Self([
            1.0, 0.0, 0.0, 0.0,
            0.0, 1.0, 0.0, 0.0,
            0.0, 0.0, 1.0, 0.0,
            x,   y,   z,   1.0,
        ])
    }

    /// Non-uniform scale matrix along X, Y, Z.
    pub const fn scale(x: f32, y: f32, z: f32) -> Self {
        Self([
            x,   0.0, 0.0, 0.0,
            0.0, y,   0.0, 0.0,
            0.0, 0.0, z,   0.0,
            0.0, 0.0, 0.0, 1.0,
        ])
    }

    /// Rotation around the X axis (pitch, in radians).
    pub fn rotate_x(radians: f32) -> Self {
        let (s, c) = radians.sin_cos();
        Self([
            1.0, 0.0, 0.0, 0.0,
            0.0, c,   s,   0.0,
            0.0, -s,  c,   0.0,
            0.0, 0.0, 0.0, 1.0,
        ])
    }

    /// Rotation around the Y axis (yaw, in radians).
    pub fn rotate_y(radians: f32) -> Self {
        let (s, c) = radians.sin_cos();
        Self([
            c,   0.0, -s,  0.0,
            0.0, 1.0, 0.0, 0.0,
            s,   0.0, c,   0.0,
            0.0, 0.0, 0.0, 1.0,
        ])
    }

    /// Rotation around the Z axis (roll, in radians).
    pub fn rotate_z(radians: f32) -> Self {
        let (s, c) = radians.sin_cos();
        Self([
            c,   s,   0.0, 0.0,
            -s,  c,   0.0, 0.0,
            0.0, 0.0, 1.0, 0.0,
            0.0, 0.0, 0.0, 1.0,
        ])
    }

    /// Builds an entity's **Model matrix** (`local space -> world space`):
    /// applies Scale -> Pitch (X) -> Yaw (Y) -> Roll (Z) -> Translation.
    pub fn model(position: vec3, rotation: Rotation, size: Size) -> Self {
        let s = Self::scale(size.x, size.y, size.z);
        let r = Self::rotate_z(rotation.roll)
            .mul(Self::rotate_y(rotation.yaw))
            .mul(Self::rotate_x(rotation.pitch));
        let t = Self::translate(position.x, position.y, position.z);
        t.mul(r).mul(s)
    }

    /// Builds the **View matrix** (`world space -> camera space`).
    /// Moves the world opposite to `camera.position`, then rotates by `-camera.yaw`
    /// so the camera looks straight down `-Z`.
    pub fn view(camera: &Camera) -> Self {
        let rot = Self::rotate_y(-camera.yaw);
        let trans = Self::translate(-camera.position.x, -camera.position.y, -camera.position.z);
        rot.mul(trans)
    }

    /// Builds a right-handed OpenGL **Perspective Projection matrix** (`camera space -> clip space`).
    /// Maps visible depth `[-near, -far]` into OpenGL NDC `[-1, +1]`.
    pub fn perspective(fov_deg: f32, aspect: f32, near: f32, far: f32) -> Self {
        let half_fov = (fov_deg.to_radians() * 0.5).max(0.01);
        let f = 1.0 / half_fov.tan();
        let safe_aspect = aspect.max(1e-4);
        let safe_near = near.max(1e-4);
        let safe_far = far.max(safe_near + 1.0);
        let inv_depth = 1.0 / (safe_near - safe_far);

        Self([
            f / safe_aspect, 0.0, 0.0,                                       0.0,
            0.0,             f,   0.0,                                       0.0,
            0.0,             0.0, (safe_far + safe_near) * inv_depth,       -1.0,
            0.0,             0.0, (2.0 * safe_far * safe_near) * inv_depth,  0.0,
        ])
    }

    /// Transforms a 3D point `(x, y, z, 1.0)` by this matrix, returning homogeneous `[x, y, z, w]`.
    pub fn transform_point(self, p: vec3) -> [f32; 4] {
        let m = &self.0;
        [
            m[0] * p.x + m[4] * p.y + m[8] * p.z + m[12],
            m[1] * p.x + m[5] * p.y + m[9] * p.z + m[13],
            m[2] * p.x + m[6] * p.y + m[10] * p.z + m[14],
            m[3] * p.x + m[7] * p.y + m[11] * p.z + m[15],
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coreSystems::systems::renderer::math::ProjectionMath::{
        focal_length, project_point, to_view_space,
    };

    #[test]
    fn identity_leaves_point_unchanged() {
        let p = vec3::new(1.5, -2.0, 3.25);
        let out = Mat4::identity().transform_point(p);
        assert_eq!(out, [1.5, -2.0, 3.25, 1.0]);
    }

    #[test]
    fn model_applies_scale_rotation_and_translation() {
        let pos = vec3::new(3.0, -1.0, -5.0);
        let rot = Rotation::default();
        let size = Size { x: 2.0, y: 3.0, z: 4.0 };
        let m = Mat4::model(pos, rot, size);
        let out = m.transform_point(vec3::new(0.5, 1.0, -0.5));
        assert!((out[0] - 4.0).abs() < 1e-5);
        assert!((out[1] - 2.0).abs() < 1e-5);
        assert!((out[2] - -7.0).abs() < 1e-5);
        assert!((out[3] - 1.0).abs() < 1e-5);
    }

    #[test]
    fn view_matrix_matches_projection_math_to_view_space() {
        let cam = Camera {
            position: vec3::new(2.0, 1.0, 4.0),
            yaw: 0.45,
            fov_deg: 60.0,
            near: 0.1,
        };
        let world = vec3::new(-1.5, 2.5, -3.0);
        let expected = to_view_space(world, &cam);
        let actual = Mat4::view(&cam).transform_point(world);

        assert!((actual[0] - expected.x).abs() < 1e-5);
        assert!((actual[1] - expected.y).abs() < 1e-5);
        assert!((actual[2] - expected.z).abs() < 1e-5);
        assert!((actual[3] - 1.0).abs() < 1e-5);
    }

    #[test]
    fn perspective_projection_matches_viewport_picking_math() {
        let width: u16 = 800;
        let height: u16 = 300;
        let cam = Camera {
            position: vec3::new(0.5, -0.25, 2.0),
            yaw: 0.2,
            fov_deg: 60.0,
            near: 0.1,
        };
        let world = vec3::new(1.0, 0.5, -4.0);

        let view = to_view_space(world, &cam);
        let focal = focal_length(height, cam.fov_deg);
        let sv = project_point(view, width, height, focal);

        let aspect = f32::from(width) / f32::from(height);
        let vp = Mat4::perspective(cam.fov_deg, aspect, cam.near, 500.0).mul(Mat4::view(&cam));
        let clip = vp.transform_point(world);
        let ndc_x = clip[0] / clip[3];
        let ndc_y = clip[1] / clip[3];
        let screen_x = (ndc_x * 0.5 + 0.5) * f32::from(width);
        let screen_y = (0.5 - ndc_y * 0.5) * f32::from(height);

        assert!((screen_x - sv.x).abs() < 1e-3);
        assert!((screen_y - sv.y).abs() < 1e-3);
    }
}
