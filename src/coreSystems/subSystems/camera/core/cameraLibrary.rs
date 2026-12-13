#![allow(non_camel_case_types, dead_code)]

use crate::coreSystems::systems::{inputScripts, renderer::Camera};

pub struct cameraData {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub yaw: f32,
    pub fov: f32,
}

impl Default for cameraData {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            yaw: 0.0,
            fov: 60.0,
        }
    }
}

/// Applies keyboard movement and rotation to `camera` using `inputScripts`.
pub fn step(camera: &mut Camera) {
    let move_speed = 0.05;
    let turn_speed = 0.03;
    let forward = [-camera.yaw.sin(), -camera.yaw.cos()];
    let right = [camera.yaw.cos(), -camera.yaw.sin()];

    if inputScripts::is_key_down("w") {
        camera.position.x += forward[0] * move_speed;
        camera.position.z += forward[1] * move_speed;
    }
    if inputScripts::is_key_down("s") {
        camera.position.x -= forward[0] * move_speed;
        camera.position.z -= forward[1] * move_speed;
    }
    if inputScripts::is_key_down("d") {
        camera.position.x += right[0] * move_speed;
        camera.position.z += right[1] * move_speed;
    }
    if inputScripts::is_key_down("a") {
        camera.position.x -= right[0] * move_speed;
        camera.position.z -= right[1] * move_speed;
    }
    if inputScripts::is_key_down("space") {
        camera.position.y += move_speed;
    }
    if inputScripts::is_key_down("shift") {
        camera.position.y -= move_speed;
    }
    if inputScripts::is_key_down("q") {
        camera.yaw += turn_speed;
    }
    if inputScripts::is_key_down("e") {
        camera.yaw -= turn_speed;
    }
}
