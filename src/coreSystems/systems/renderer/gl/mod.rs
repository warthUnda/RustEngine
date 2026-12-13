//! OpenGL (`glow`) GPU renderer submodules.

pub mod mesh;
pub mod renderer;
pub mod scene;
pub mod shaders;

pub use renderer::GlRenderer;
pub use scene::{RenderInstance, collect_render_instances_into};
