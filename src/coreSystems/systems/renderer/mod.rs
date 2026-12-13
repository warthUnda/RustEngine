//! OpenGL (`glow`) 3D renderer module.
//!
//! Layout:
//! - `gl/shaders.rs`  — GLSL 330 core vertex & fragment shaders + program compiler
//! - `gl/mesh.rs`     — VAO / VBO / EBO GPU mesh upload from `VerticeData`
//! - `gl/scene.rs`    — Collects per-entity `RenderInstance`s from `ecsStorage`
//! - `gl/renderer.rs` — `GlRenderer` lifecycle (`new`, `paint`, `destroy`)
//! - `math/MatrixMath.rs`     — 4x4 column-major Model / View / Projection matrices
//! - `math/ProjectionMath.rs` — `Camera` struct & CPU projection helpers for viewport picking

pub mod gl;
pub mod math;
#[allow(non_snake_case)]
pub mod renderConfigs;

#[allow(unused_imports)]
pub use gl::{GlRenderer, RenderInstance, collect_render_instances_into};
#[allow(unused_imports)]
pub use math::{MatrixMath::Mat4, ProjectionMath::Camera};
