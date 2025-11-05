use glium::{Display, VertexBuffer, IndexBuffer};
use glium::index::PrimitiveType;
use glium::glutin::surface::WindowSurface;

#[derive(Copy, Clone)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
}

implement_vertex!(Vertex, position, normal);

/// radius: radio de la esfera
/// latitude_segments: número de segmentos en latitud (vertical)
/// longitude_segments: número de segmentos en longitud (horizontal)
pub fn create_sphere(
    display: &Display<WindowSurface>,
    radius: f32,
    latitude_segments: u32,
    longitude_segments: u32,
) -> (VertexBuffer<Vertex>, IndexBuffer<u32>) {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();

    // Generar vértices
    for lat in 0..=latitude_segments {
        let theta = lat as f32 * std::f32::consts::PI / latitude_segments as f32;
        let sin_theta = theta.sin();
        let cos_theta = theta.cos();

        for lon in 0..=longitude_segments {
            let phi = lon as f32 * 2.0 * std::f32::consts::PI / longitude_segments as f32;
            let sin_phi = phi.sin();
            let cos_phi = phi.cos();

            let x = cos_phi * sin_theta;
            let y = cos_theta;
            let z = sin_phi * sin_theta;

            vertices.push(Vertex {
                position: [radius * x, radius * y, radius * z],
                normal: [x, y, z],
            });
        }
    }

    // Generar índices
    for lat in 0..latitude_segments {
        for lon in 0..longitude_segments {
            let first = lat * (longitude_segments + 1) + lon;
            let second = first + longitude_segments + 1;

            indices.push(first);
            indices.push(second);
            indices.push(first + 1);

            indices.push(second);
            indices.push(second + 1);
            indices.push(first + 1);
        }
    }

    let vertex_buffer = VertexBuffer::new(display, &vertices).unwrap();
    let index_buffer = IndexBuffer::new(display, PrimitiveType::TrianglesList, &indices).unwrap();

    (vertex_buffer, index_buffer)
}
