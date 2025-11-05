use glium::Surface;
use cgmath::{Matrix4, Point3, Vector3, Rad};
use std::time::Instant;
use winit::event::{Event, WindowEvent};
use winit::event_loop::EventLoop;

#[macro_use]
extern crate glium;

mod sphere;
mod shaders;

fn main() {
    // Configuración de la ventana y contexto OpenGL
    let event_loop = EventLoop::new().unwrap();
    let (window, display) = glium::backend::glutin::SimpleWindowBuilder::new()
        .with_title("Dynamic Star Shader - Rust")
        .with_inner_size(1024, 768)
        .build(&event_loop);

    // Generar geometría de la esfera
    let (vertex_buffer, index_buffer) = sphere::create_sphere(&display, 1.0, 64, 64);

    // Compilar shaders
    let program = glium::Program::from_source(
        &display,
        shaders::VERTEX_SHADER,
        shaders::FRAGMENT_SHADER,
        None,
    )
    .unwrap();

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

    // Loop principal
    event_loop.run(move |event, window_target| {
        match event {
            Event::WindowEvent { event, .. } => match event {
                WindowEvent::CloseRequested => {
                    window_target.exit();
                }
                WindowEvent::Resized(new_size) => {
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

                    let model_array: [[f32; 4]; 4] = model.into();
                    let view_array: [[f32; 4]; 4] = view.into();
                    let perspective_array: [[f32; 4]; 4] = perspective.into();

                    // Uniformes para los shaders
                    let uniforms = uniform! {
                        model: model_array,
                        view: view_array,
                        projection: perspective_array,
                        time: elapsed,
                        camera_pos: [0.0f32, 0.0f32, 3.5f32],
                    };

                    // Renderizar
                    let mut target = display.draw();
                    target.clear_color_and_depth((0.0, 0.0, 0.0, 1.0), 1.0);

                    target
                        .draw(
                            &vertex_buffer,
                            &index_buffer,
                            &program,
                            &uniforms,
                            &params,
                        )
                        .unwrap();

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
