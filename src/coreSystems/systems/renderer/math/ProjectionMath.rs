#![allow(non_snake_case, dead_code)]

use crate::coreSystems::model::Geometry::vec3;

/// Projected 2D screen-space vertex carrying reciprocal depth (`1 / -z`).
#[derive(Debug, Clone, Copy, Default)]
pub struct ScreenVertex {
    pub x: f32,
    pub y: f32,
    pub inv_z: f32,
}

/// Simple perspective camera looking down `-Z` in view space.
#[derive(Debug, Clone, Copy)]
pub struct Camera {
    pub position: vec3,
    pub yaw: f32,
    pub fov_deg: f32,
    pub near: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            position: vec3::new(0.0, 0.0, 0.0),
            yaw: 0.0,
            fov_deg: 60.0,
            near: 0.1,
        }
    }
}

pub fn rotate_y(p: vec3, angle: f32) -> vec3 {
    let (s, c) = angle.sin_cos();
    vec3::new(p.x * c + p.z * s, p.y, -p.x * s + p.z * c)
}

/// Transforms a world-space point into camera view space.
pub fn to_view_space(point: vec3, camera: &Camera) -> vec3 {
    let translated = point.sub(camera.position);
    rotate_y(translated, -camera.yaw)
}

/// Computes the unnormalized face normal for triangle `(a, b, c)`.
pub fn face_normal(a: vec3, b: vec3, c: vec3) -> vec3 {
    b.sub(a).cross(c.sub(a))
}

/// Returns `true` if a view-space triangle faces away from the camera (`normal.z <= 0`).
pub fn is_backface(a: vec3, b: vec3, c: vec3) -> bool {
    face_normal(a, b, c).z <= 0.0
}

/// Sutherland-Hodgman near-plane clipping (`z <= -near`).
pub fn clip_near(poly: &[vec3], near: f32) -> Vec<vec3> {
    let mut out = Vec::with_capacity(poly.len() + 1);
    let n = poly.len();
    for i in 0..n {
        let a = poly[i];
        let b = poly[(i + 1) % n];
        let a_in = a.z <= -near;
        let b_in = b.z <= -near;

        if a_in {
            out.push(a);
        }
        if a_in != b_in {
            let denom = b.z - a.z;
            if denom.abs() > f32::EPSILON {
                let t = (-near - a.z) / denom;
                out.push(a.add(b.sub(a).scale(t)));
            }
        }
    }
    out
}

/// Computes focal length in pixels for the given viewport height and vertical FOV.
pub fn focal_length(height: u16, fov_deg: f32) -> f32 {
    let half_fov = (fov_deg.to_radians() * 0.5).max(0.01);
    (f32::from(height) * 0.5) / half_fov.tan()
}

/// Projects a view-space point (`z < 0`) into screen-space pixel coordinates.
pub fn project_point(view_point: vec3, width: u16, height: u16, focal: f32) -> ScreenVertex {
    let z = (-view_point.z).max(1e-5);
    let inv_z = 1.0 / z;
    ScreenVertex {
        x: f32::from(width) * 0.5 + view_point.x * focal * inv_z,
        y: f32::from(height) * 0.5 - view_point.y * focal * inv_z,
        inv_z,
    }
}
