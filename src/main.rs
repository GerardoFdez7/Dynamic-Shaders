use glium::Surface;
use cgmath::{Matrix4, Point3, Vector3, Rad};
use glium::{VertexBuffer, IndexBuffer};
use glium::index::PrimitiveType;
use glium::texture::{Texture2d, RawImage2d};
use std::time::Instant;
use winit::event::{Event, WindowEvent};
use winit::event_loop::EventLoop;

#[macro_use]
extern crate glium;

mod sphere;
mod blit;
mod software_renderer;
mod glsl;

fn main() {
    // Configuración de la ventana y contexto OpenGL
    let event_loop = EventLoop::new().unwrap();
    let (window, display) = glium::backend::glutin::SimpleWindowBuilder::new()
        .with_title("Dynamic Star Shader - Rust")
        .with_inner_size(1024, 768)
        .build(&event_loop);

    let blit_vertices = vec![
        blit::BlitVertex { position: [-1.0, -1.0], tex_coords: [0.0, 0.0] },
        blit::BlitVertex { position: [ 1.0, -1.0], tex_coords: [1.0, 0.0] },
        blit::BlitVertex { position: [ 1.0,  1.0], tex_coords: [1.0, 1.0] },
        blit::BlitVertex { position: [-1.0,  1.0], tex_coords: [0.0, 1.0] },
    ];
    let blit_indices: Vec<u16> = vec![0, 1, 2, 0, 2, 3];
    let blit_vbo: VertexBuffer<blit::BlitVertex> = VertexBuffer::new(&display, &blit_vertices).unwrap();
    let blit_ibo: IndexBuffer<u16> = IndexBuffer::new(&display, PrimitiveType::TrianglesList, &blit_indices).unwrap();
    let blit_program = glium::Program::from_source(&display, blit::BLIT_VERTEX, blit::BLIT_FRAGMENT, None).unwrap();

    // Parámetros de renderizado
    let params = glium::DrawParameters {
        depth: glium::Depth {
            test: glium::DepthTest::IfLess,
            write: true,
            ..Default::default()
        },
        backface_culling: glium::BackfaceCullingMode::CullClockwise,
        ..Default::default()
    };

    let start_time = Instant::now();
    let mut fb_width: u32 = 1024;
    let mut fb_height: u32 = 768;

    // Loop principal
    event_loop.run(move |event, window_target| {
        match event {
            Event::WindowEvent { event, .. } => match event {
                WindowEvent::CloseRequested => {
                    window_target.exit();
                }
                WindowEvent::Resized(new_size) => {
                    fb_width = new_size.width;
                    fb_height = new_size.height;
                    display.resize(new_size.into());
                }
                WindowEvent::RedrawRequested => {
                    // Calcular tiempo transcurrido
                    let elapsed = start_time.elapsed().as_secs_f32();

                // Configurar matrices de transformación
                let view = Matrix4::look_at_rh(
                    Point3::new(0.0, 0.0, 3.5),
                    Point3::new(0.0, 0.0, 0.0),
                    Vector3::new(0.0, 1.0, 0.0),
                );

                let perspective = cgmath::perspective(
                    Rad(std::f32::consts::PI / 4.0),
                    1024.0 / 768.0,
                    0.1,
                    100.0,
                );

                // Rotación lenta de la estrella
                let model = Matrix4::from_angle_y(Rad(elapsed * 0.1));

                    let pixels = software_renderer::render_cpu(
                        fb_width,
                        fb_height,
                        elapsed,
                        model,
                        view,
                        perspective,
                        [0.0f32, 0.0f32, 3.5f32],
                    );
                    let raw = RawImage2d::from_raw_rgba_reversed(&pixels, (fb_width, fb_height));
                    let tex = Texture2d::new(&display, raw).unwrap();
                    let mut target = display.draw();
                    target.clear_color(0.0, 0.0, 0.0, 1.0);
                    let uniforms = uniform! { tex: &tex };
                    target.draw(&blit_vbo, &blit_ibo, &blit_program, &uniforms, &glium::DrawParameters::default()).unwrap();
                    target.finish().unwrap();
                }
                _ => {}
            },
            Event::AboutToWait => {
                window.request_redraw();
            }
            _ => {}
        }
    }).unwrap();
}
