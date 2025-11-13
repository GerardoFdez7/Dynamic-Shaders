#[derive(Copy, Clone)]
pub struct BlitVertex { pub position: [f32; 2], pub tex_coords: [f32; 2] }
implement_vertex!(BlitVertex, position, tex_coords);

pub const BLIT_VERTEX: &str = r#"
    #version 140
    in vec2 position;
    in vec2 tex_coords;
    out vec2 v_tex;
    void main() {
        gl_Position = vec4(position, 0.0, 1.0);
        v_tex = tex_coords;
    }
"#;

pub const BLIT_FRAGMENT: &str = r#"
    #version 140
    in vec2 v_tex;
    out vec4 color;
    uniform sampler2D tex;
    void main() {
        color = texture(tex, v_tex);
    }
"#;
