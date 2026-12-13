//! Main OpenGL (`glow`) 3D renderer.
//!
//! Lifecycle:
//! 1. `GlRenderer::new(gl)` — called once on startup inside `RuntimeGuiApp::new`.
//!    Compiles the shader program, caches uniform locations, and uploads every shape
//!    in `verticeTable::SHAPES` to GPU buffers (VAO/VBO/EBO).
//! 2. `GlRenderer::paint(...)` — called every frame inside an `egui_glow::CallbackFn`.
//!    Clears the viewport's color + depth buffer, enables 3D depth testing & backface
//!    culling, and draws every `RenderInstance` from the ECS.
//! 3. `GlRenderer::destroy(gl)` — called once on shutdown inside `RuntimeGuiApp::on_exit`.

use glow::HasContext;

use crate::coreSystems::{
    model::verticeInfo::verticeTable::SHAPES,
    systems::renderer::{
        gl::{mesh::GpuMesh, scene::RenderInstance, shaders::compile_program},
        math::{MatrixMath::Mat4, ProjectionMath::Camera},
    },
};

/// Far clipping plane distance for the OpenGL perspective projection.
const FAR_PLANE: f32 = 500.0;

/// Holds all persistent GPU resources needed to render the 3D scene.
pub struct GlRenderer {
    program: glow::Program,
    u_mvp: Option<glow::UniformLocation>,
    u_model: Option<glow::UniformLocation>,
    u_color: Option<glow::UniformLocation>,
    /// One `GpuMesh` per shape ID in `verticeTable::SHAPES` (`0 = cube`, `1 = plane`, ...).
    meshes: Vec<GpuMesh>,
}

impl GlRenderer {
    /// Initializes shaders, uniform locations, and GPU mesh buffers for all built-in shapes.
    pub fn new(gl: &glow::Context) -> Result<Self, String> {
        let program = compile_program(gl)?;

        // Look up shader uniform locations once at startup (avoids string lookups every frame).
        let (u_mvp, u_model, u_color) = unsafe {
            (
                gl.get_uniform_location(program, "u_mvp"),
                gl.get_uniform_location(program, "u_model"),
                gl.get_uniform_location(program, "u_color"),
            )
        };

        // Upload each shape from `SHAPES` into its own VAO/VBO/EBO.
        let mut meshes = Vec::with_capacity(SHAPES.len());
        for shape in SHAPES.iter() {
            meshes.push(GpuMesh::from_vertice_data(gl, shape)?);
        }

        Ok(Self {
            program,
            u_mvp,
            u_model,
            u_color,
            meshes,
        })
    }

    /// Renders `instances` from `camera` into the given pixel rectangle `[x, y, width, height]`.
    pub fn paint(
        &self,
        gl: &glow::Context,
        viewport_px: [i32; 4],
        camera: &Camera,
        instances: &[RenderInstance],
        clear_color: [f32; 4],
    ) {
        let [x, y, width, height] = viewport_px;
        if width <= 0 || height <= 0 {
            return;
        }

        // Compute Projection * View once per frame (shared by every entity).
        let aspect = width as f32 / height as f32;
        let projection = Mat4::perspective(camera.fov_deg, aspect, camera.near, FAR_PLANE);
        let view = Mat4::view(camera);
        let view_proj = projection.mul(view);

        unsafe {
            // 1. Restrict drawing and clearing strictly to the editor's 3D viewport rectangle.
            gl.viewport(x, y, width, height);
            gl.enable(glow::SCISSOR_TEST);
            gl.scissor(x, y, width, height);

            // 2. Clear both color and depth buffers inside the viewport.
            gl.clear_color(
                clear_color[0],
                clear_color[1],
                clear_color[2],
                clear_color[3],
            );
            gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);

            // 3. Configure 3D hardware pipeline state:
            //    - DEPTH_TEST: nearer triangles overwrite farther triangles via the 24-bit Z-buffer.
            //    - CULL_FACE: skip back-facing triangles (`VerticeData` uses CCW front faces).
            gl.enable(glow::DEPTH_TEST);
            gl.depth_func(glow::LESS);
            gl.enable(glow::CULL_FACE);
            gl.cull_face(glow::BACK);
            gl.front_face(glow::CCW);

            // 4. Activate our shader program.
            gl.use_program(Some(self.program));

            // 5. Draw each ECS entity by uploading its matrices & color, then drawing its shape VAO.
            for inst in instances {
                let Some(mesh) = self.meshes.get(inst.shape_id) else {
                    continue;
                };
                let mvp = view_proj.mul(inst.model);

                gl.uniform_matrix_4_f32_slice(self.u_mvp.as_ref(), false, &mvp.0);
                gl.uniform_matrix_4_f32_slice(self.u_model.as_ref(), false, &inst.model.0);
                gl.uniform_3_f32(
                    self.u_color.as_ref(),
                    inst.color[0],
                    inst.color[1],
                    inst.color[2],
                );

                mesh.draw(gl);
            }

            // 6. Cleanly unbind VAO/program and disable 3D-only states before returning to `egui`.
            gl.bind_vertex_array(None);
            gl.use_program(None);
            gl.disable(glow::CULL_FACE);
            gl.disable(glow::DEPTH_TEST);
        }
    }

    /// Frees the shader program and all cached shape buffers on shutdown.
    pub fn destroy(&self, gl: &glow::Context) {
        for mesh in &self.meshes {
            mesh.destroy(gl);
        }
        unsafe {
            gl.delete_program(self.program);
        }
    }
}
