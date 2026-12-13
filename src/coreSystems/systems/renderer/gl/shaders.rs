//! GLSL 330 core vertex & fragment shaders and shader program compilation.
//!
//! How the GPU shader pipeline runs for every draw call:
//! 1. **Vertex Shader** runs once per vertex in the mesh:
//!    transforms local vertex position `a_pos` into clip space (`gl_Position`)
//!    using `u_mvp`, and forwards `v_world_pos` to the fragment shader.
//! 2. **Rasterizer** (hardware on the GPU) turns triangles into pixels (fragments).
//! 3. **Fragment Shader** runs once per visible pixel:
//!    computes a crisp flat face normal from `v_world_pos` using GPU screen-space
//!    derivatives (`dFdx`/`dFdy`), shades it with a simple directional sun light,
//!    and outputs the final RGBA pixel color.

use glow::HasContext;

/// Vertex shader: transforms each local mesh vertex into clip space and world space.
pub const VERTEX_SHADER_SRC: &str = r#"#version 330 core
// Attribute 0 comes from our VBO (see `mesh.rs` -> `vertex_attrib_pointer_f32`).
layout(location = 0) in vec3 a_pos;

// Uniforms are set once per entity before calling `gl.draw_elements`.
uniform mat4 u_mvp;   // Projection * View * Model (local -> clip space)
uniform mat4 u_model; // Model matrix only (local -> world space, for lighting)

out vec3 v_world_pos;

void main() {
    vec4 world = u_model * vec4(a_pos, 1.0);
    v_world_pos = world.xyz;
    gl_Position = u_mvp * vec4(a_pos, 1.0);
}
"#;

/// Fragment shader: flat-shades each triangle face with ambient + directional light.
pub const FRAGMENT_SHADER_SRC: &str = r#"#version 330 core
in vec3 v_world_pos;

uniform vec3 u_color; // Entity RGB color in [0.0, 1.0]

out vec4 frag_color;

void main() {
    // Compute the triangle's flat surface normal directly from neighboring pixel positions.
    // This gives 3D depth shading without needing per-vertex normal arrays in the VBO.
    vec3 normal = normalize(cross(dFdx(v_world_pos), dFdy(v_world_pos)));

    // Fixed sun direction from upper-right-front.
    vec3 light_dir = normalize(vec3(0.45, 0.80, 0.40));
    float diffuse = max(dot(normal, light_dir), 0.0);

    // Combine soft ambient light (0.35) + directional sunlight (0.65).
    float shade = 0.35 + 0.65 * diffuse;
    frag_color = vec4(u_color * shade, 1.0);
}
"#;

/// Compiles a single GLSL shader stage (`VERTEX_SHADER` or `FRAGMENT_SHADER`).
unsafe fn compile_stage(
    gl: &glow::Context,
    shader_type: u32,
    source: &str,
) -> Result<glow::Shader, String> {
    unsafe {
        let shader = gl.create_shader(shader_type)?;
        gl.shader_source(shader, source);
        gl.compile_shader(shader);

        if !gl.get_shader_compile_status(shader) {
            let log = gl.get_shader_info_log(shader);
            gl.delete_shader(shader);
            return Err(format!("OpenGL shader compile error:\n{log}"));
        }
        Ok(shader)
    }
}

/// Compiles the vertex + fragment shaders and links them into a usable `glow::Program`.
pub fn compile_program(gl: &glow::Context) -> Result<glow::Program, String> {
    unsafe {
        let vs = compile_stage(gl, glow::VERTEX_SHADER, VERTEX_SHADER_SRC)?;
        let fs = match compile_stage(gl, glow::FRAGMENT_SHADER, FRAGMENT_SHADER_SRC) {
            Ok(shader) => shader,
            Err(err) => {
                gl.delete_shader(vs);
                return Err(err);
            }
        };

        let program = gl.create_program()?;
        gl.attach_shader(program, vs);
        gl.attach_shader(program, fs);
        gl.link_program(program);

        // Once linked into `program`, the individual shader objects are no longer needed.
        gl.detach_shader(program, vs);
        gl.detach_shader(program, fs);
        gl.delete_shader(vs);
        gl.delete_shader(fs);

        if !gl.get_program_link_status(program) {
            let log = gl.get_program_info_log(program);
            gl.delete_program(program);
            return Err(format!("OpenGL program link error:\n{log}"));
        }

        Ok(program)
    }
}
