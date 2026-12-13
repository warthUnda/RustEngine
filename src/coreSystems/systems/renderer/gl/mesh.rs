//! GPU mesh buffers (VAO, VBO, EBO) built from `VerticeData`.
//!
//! In OpenGL, a static mesh lives in GPU memory using three objects:
//! - **VBO (`ARRAY_BUFFER`)**: raw vertex positions `[x0, y0, z0, x1, y1, z1, ...]`.
//! - **EBO (`ELEMENT_ARRAY_BUFFER`)**: triangle index list `[i0, i1, i2, ...]` referencing the VBO.
//! - **VAO (Vertex Array Object)**: remembers the VBO/EBO bindings and how each vertex attribute
//!   (like `layout(location = 0) in vec3 a_pos`) is laid out in memory.

use glow::HasContext;

use crate::coreSystems::model::{Geometry::vec3, verticeInfo::verticeData::VerticeData};

/// A static indexed mesh already uploaded to GPU memory.
pub struct GpuMesh {
    pub vao: glow::VertexArray,
    pub vbo: glow::Buffer,
    pub ebo: glow::Buffer,
    pub index_count: i32,
    pub tri_count: usize,
}

/// Flattens `&[vec3]` into a tightly packed `[x, y, z, ...]` float buffer for the VBO.
pub fn pack_vertices_f32(vertices: &[vec3]) -> Vec<f32> {
    let mut out = Vec::with_capacity(vertices.len() * 3);
    for v in vertices {
        out.push(v.x);
        out.push(v.y);
        out.push(v.z);
    }
    out
}

/// Flattens `&[[usize; 3]]` triangle indices into `u32` indices for the EBO, skipping invalid slots.
pub fn pack_indices_u32(indices: &[[usize; 3]], vertex_count: usize) -> Vec<u32> {
    let mut out = Vec::with_capacity(indices.len() * 3);
    for &[i0, i1, i2] in indices {
        if i0 >= vertex_count || i1 >= vertex_count || i2 >= vertex_count {
            continue;
        }
        out.push(i0 as u32);
        out.push(i1 as u32);
        out.push(i2 as u32);
    }
    out
}

/// Reinterprets a POD slice (`&[f32]` or `&[u32]`) as raw bytes for `gl.buffer_data_u8_slice`.
fn slice_as_bytes<T: Copy>(slice: &[T]) -> &[u8] {
    unsafe {
        std::slice::from_raw_parts(slice.as_ptr().cast::<u8>(), std::mem::size_of_val(slice))
    }
}

impl GpuMesh {
    /// Uploads a `VerticeData` mesh once into a GPU VAO + VBO + EBO.
    pub fn from_vertice_data(gl: &glow::Context, mesh: &VerticeData) -> Result<Self, String> {
        let vertices = pack_vertices_f32(&mesh.vertices);
        let indices = pack_indices_u32(&mesh.indices, mesh.vertices.len());
        let tri_count = indices.len() / 3;

        unsafe {
            // 1. Create and bind the VAO first so it records the VBO, EBO, and attribute layout.
            let vao = gl.create_vertex_array()?;
            gl.bind_vertex_array(Some(vao));

            // 2. Upload vertex positions into the VBO (`ARRAY_BUFFER`).
            let vbo = gl.create_buffer()?;
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
            gl.buffer_data_u8_slice(
                glow::ARRAY_BUFFER,
                slice_as_bytes(&vertices),
                glow::STATIC_DRAW,
            );

            // 3. Upload triangle indices into the EBO (`ELEMENT_ARRAY_BUFFER`).
            let ebo = gl.create_buffer()?;
            gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(ebo));
            gl.buffer_data_u8_slice(
                glow::ELEMENT_ARRAY_BUFFER,
                slice_as_bytes(&indices),
                glow::STATIC_DRAW,
            );

            // 4. Tell OpenGL how to read `layout(location = 0) in vec3 a_pos` from the VBO:
            //    - index = 0 (matches `location = 0` in the vertex shader)
            //    - size = 3 floats per vertex (x, y, z)
            //    - stride = 3 * 4 bytes = 12 bytes between consecutive vertices
            //    - offset = 0 bytes from the start of each vertex
            let stride = (3 * std::mem::size_of::<f32>()) as i32;
            gl.enable_vertex_attrib_array(0);
            gl.vertex_attrib_pointer_f32(0, 3, glow::FLOAT, false, stride, 0);

            // 5. Unbind the VAO so later GL calls do not accidentally mutate its state.
            gl.bind_vertex_array(None);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
            gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, None);

            Ok(Self {
                vao,
                vbo,
                ebo,
                index_count: indices.len() as i32,
                tri_count,
            })
        }
    }

    /// Issues an indexed triangle draw call for this mesh (shader + uniforms must already be bound).
    pub fn draw(&self, gl: &glow::Context) {
        if self.index_count <= 0 {
            return;
        }
        unsafe {
            gl.bind_vertex_array(Some(self.vao));
            gl.draw_elements(glow::TRIANGLES, self.index_count, glow::UNSIGNED_INT, 0);
        }
    }

    /// Releases the GPU VAO, VBO, and EBO handles.
    pub fn destroy(&self, gl: &glow::Context) {
        unsafe {
            gl.delete_vertex_array(self.vao);
            gl.delete_buffer(self.vbo);
            gl.delete_buffer(self.ebo);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coreSystems::model::verticeInfo::verticeData::getCubeVertice;

    #[test]
    fn packs_cube_vertices_and_indices_for_gpu_upload() {
        let cube = getCubeVertice();
        let verts = pack_vertices_f32(&cube.vertices);
        let idx = pack_indices_u32(&cube.indices, cube.vertices.len());

        assert_eq!(verts.len(), cube.vertices.len() * 3);
        assert_eq!(idx.len(), cube.indices.len() * 3);
        assert_eq!(verts[0..3], [-0.5, 0.5, 0.5]);
        assert_eq!(idx[0..3], [0, 1, 2]);
    }

    #[test]
    fn pack_indices_skips_out_of_bounds_triangles() {
        let idx = pack_indices_u32(&[[0, 1, 2], [0, 99, 2]], 3);
        assert_eq!(idx, vec![0, 1, 2]);
    }
}
