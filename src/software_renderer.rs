use cgmath::{Matrix4, Vector3, Vector4, InnerSpace, SquareMatrix};

fn fade(t: Vector3<f32>) -> Vector3<f32> {
    Vector3::new(
        t.x * t.x * t.x * (t.x * (t.x * 6.0 - 15.0) + 10.0),
        t.y * t.y * t.y * (t.y * (t.y * 6.0 - 15.0) + 10.0),
        t.z * t.z * t.z * (t.z * (t.z * 6.0 - 15.0) + 10.0),
    )
}

fn fract(x: f32) -> f32 { x - x.floor() }

fn hash3(i: Vector3<i32>) -> Vector3<f32> {
    let x = (i.x as f32 * 127.1 + i.y as f32 * 311.7 + i.z as f32 * 74.7).sin() * 43758.5453;
    let y = (i.x as f32 * 269.5 + i.y as f32 * 183.3 + i.z as f32 * 246.1).sin() * 43758.5453;
    let z = (i.x as f32 * 419.2 + i.y as f32 * 371.9 + i.z as f32 * 12.4).sin() * 43758.5453;
    Vector3::new(fract(x) * 2.0 - 1.0, fract(y) * 2.0 - 1.0, fract(z) * 2.0 - 1.0)
}

fn perlin(p: Vector3<f32>) -> f32 {
    let pi0 = Vector3::new(p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32);
    let pi1 = pi0 + Vector3::new(1, 1, 1);
    let pf0 = Vector3::new(p.x.fract(), p.y.fract(), p.z.fract());
    let pf1 = pf0 - Vector3::new(1.0, 1.0, 1.0);
    let g000 = hash3(Vector3::new(pi0.x, pi0.y, pi0.z));
    let g100 = hash3(Vector3::new(pi1.x, pi0.y, pi0.z));
    let g010 = hash3(Vector3::new(pi0.x, pi1.y, pi0.z));
    let g110 = hash3(Vector3::new(pi1.x, pi1.y, pi0.z));
    let g001 = hash3(Vector3::new(pi0.x, pi0.y, pi1.z));
    let g101 = hash3(Vector3::new(pi1.x, pi0.y, pi1.z));
    let g011 = hash3(Vector3::new(pi0.x, pi1.y, pi1.z));
    let g111 = hash3(Vector3::new(pi1.x, pi1.y, pi1.z));
    let n000 = g000.dot(pf0);
    let n100 = g100.dot(Vector3::new(pf1.x, pf0.y, pf0.z));
    let n010 = g010.dot(Vector3::new(pf0.x, pf1.y, pf0.z));
    let n110 = g110.dot(Vector3::new(pf1.x, pf1.y, pf0.z));
    let n001 = g001.dot(Vector3::new(pf0.x, pf0.y, pf1.z));
    let n101 = g101.dot(Vector3::new(pf1.x, pf0.y, pf1.z));
    let n011 = g011.dot(Vector3::new(pf0.x, pf1.y, pf1.z));
    let n111 = g111.dot(pf1);
    let f = fade(pf0);
    let nx00 = n000 + (n100 - n000) * f.x;
    let nx10 = n010 + (n110 - n010) * f.x;
    let nx01 = n001 + (n101 - n001) * f.x;
    let nx11 = n011 + (n111 - n011) * f.x;
    let nxy0 = nx00 + (nx10 - nx00) * f.y;
    let nxy1 = nx01 + (nx11 - nx01) * f.y;
    let nxyz = nxy0 + (nxy1 - nxy0) * f.z;
    2.2 * nxyz
}

fn fbm(p: Vector3<f32>) -> f32 {
    let mut sum = 0.0;
    let mut freq = 1.0;
    let mut amp = 0.5;
    for _ in 0..5 {
        sum += perlin(p * freq) * amp;
        freq *= 2.0;
        amp *= 0.5;
    }
    sum
}

fn cellular(p: Vector3<f32>) -> f32 {
    let i = Vector3::new(p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32);
    let f = Vector3::new(p.x.fract(), p.y.fract(), p.z.fract());
    let mut min_dist = 1.0;
    for x in -1..=1 {
        for y in -1..=1 {
            for z in -1..=1 {
                let neighbor = Vector3::new(x, y, z);
                let ip = i + neighbor;
                let hx = fract((ip.x as f32 * 12.9898 + ip.y as f32 * 78.233 + ip.z as f32 * 45.164).sin() * 43758.5453);
                let hy = fract((ip.x as f32 * 93.9898 + ip.y as f32 * 67.345 + ip.z as f32 * 11.135).sin() * 43758.5453);
                let hz = fract((ip.x as f32 * 34.2345 + ip.y as f32 * 89.234 + ip.z as f32 * 73.127).sin() * 43758.5453);
                let point = Vector3::new(hx, hy, hz);
                let diff = neighbor.cast::<f32>().unwrap() + point - f;
                let dist = diff.magnitude();
                if dist < min_dist { min_dist = dist; }
            }
        }
    }
    min_dist
}

fn temperature_gradient(t: f32) -> Vector3<f32> {
    let tt = if t < 0.0 { 0.0 } else if t > 1.0 { 1.0 } else { t };
    if tt < 0.2 {
        let lt = tt / 0.2;
        Vector3::new(0.05, 0.0, 0.0) * (1.0 - lt) + Vector3::new(0.5, 0.0, 0.0) * lt
    } else if tt < 0.4 {
        let lt = (tt - 0.2) / 0.2;
        Vector3::new(0.5, 0.0, 0.0) * (1.0 - lt) + Vector3::new(1.0, 0.0, 0.0) * lt
    } else if tt < 0.6 {
        let lt = (tt - 0.4) / 0.2;
        Vector3::new(1.0, 0.0, 0.0) * (1.0 - lt) + Vector3::new(1.0, 0.5, 0.0) * lt
    } else if tt < 0.8 {
        let lt = (tt - 0.6) / 0.2;
        Vector3::new(1.0, 0.5, 0.0) * (1.0 - lt) + Vector3::new(1.0, 1.0, 0.0) * lt
    } else {
        let lt = (tt - 0.8) / 0.2;
        Vector3::new(1.0, 1.0, 0.0) * (1.0 - lt) + Vector3::new(1.0, 1.0, 1.0) * lt
    }
}

pub fn render_cpu(width: u32, height: u32, time: f32, model: Matrix4<f32>, view: Matrix4<f32>, projection: Matrix4<f32>, camera_pos: [f32; 3]) -> Vec<u8> {
    let inv_view_proj = (projection * view).invert().unwrap();
    let inv_model = model.invert().unwrap();
    let cam = Vector3::new(camera_pos[0], camera_pos[1], camera_pos[2]);
    let mut pixels = vec![0u8; (width * height * 4) as usize];
    for y in 0..height {
        for x in 0..width {
            let ndc_x = 2.0 * ((x as f32 + 0.5) / width as f32) - 1.0;
            let ndc_y = 1.0 - 2.0 * ((y as f32 + 0.5) / height as f32);
            let near = inv_view_proj * Vector4::new(ndc_x, ndc_y, -1.0, 1.0);
            let far = inv_view_proj * Vector4::new(ndc_x, ndc_y, 1.0, 1.0);
            let near3 = (near.truncate()) / near.w;
            let far3 = (far.truncate()) / far.w;
            let ro_world = near3;
            let rd_world = (far3 - near3).normalize();
            let ro_model = (inv_model * ro_world.extend(1.0)).truncate();
            let rd_model = (inv_model * rd_world.extend(0.0)).truncate().normalize();
            let b = 2.0 * ro_model.dot(rd_model);
            let c = ro_model.dot(ro_model) - 1.0;
            let disc = b * b - 4.0 * c;
            let idx = ((y * width + x) * 4) as usize;
            if disc < 0.0 {
                pixels[idx] = 0;
                pixels[idx + 1] = 0;
                pixels[idx + 2] = 0;
                pixels[idx + 3] = 255;
                continue;
            }
            let sqrt_disc = disc.sqrt();
            let mut t = (-b - sqrt_disc) * 0.5;
            if t <= 0.0 { t = (-b + sqrt_disc) * 0.5; }
            if t <= 0.0 {
                pixels[idx] = 0;
                pixels[idx + 1] = 0;
                pixels[idx + 2] = 0;
                pixels[idx + 3] = 255;
                continue;
            }
            let p_model = ro_model + rd_model * t;
            let n_model = p_model.normalize();
            let p_world = (model * p_model.extend(1.0)).truncate();
            let n_world = (model * n_model.extend(0.0)).truncate().normalize();
            let base_scale = 2.0;
            let base_time_speed = 0.3;
            let noise_pos_base = p_model * base_scale + Vector3::new(time * base_time_speed, time * base_time_speed, time * base_time_speed);
            let mut base_activity = fbm(noise_pos_base);
            base_activity = (base_activity + 1.0) * 0.5;
            let cellular_scale = 3.0;
            let cellular_contrib = cellular(p_model * cellular_scale + Vector3::new(time * 0.4, time * 0.4, time * 0.4));
            let cellular_effect = (1.0 - cellular_contrib).powf(2.0);
            let combined_noise = base_activity * (1.0 - 0.4 * cellular_effect) + 0.4 * cellular_effect;
            let pulse = (time * 1.5).sin() * 0.5 + 0.5;
            let mut intensity = combined_noise + pulse * 0.15;
            let mut energy_spike = perlin(p_model * 8.0 + Vector3::new(time * 2.0, time * 2.0, time * 2.0));
            energy_spike = ((energy_spike - 0.4) / (0.6 - 0.4)).max(0.0).min(1.0);
            intensity += energy_spike * 0.3;
            if intensity < 0.0 { intensity = 0.0; }
            if intensity > 1.0 { intensity = 1.0; }
            let mut base_color = temperature_gradient(intensity);
            let view_dir = (cam - p_world).normalize();
            let fresnel = (1.0 - n_world.dot(view_dir).abs()).powf(3.0);
            let corona_color = Vector3::new(1.0, 0.9, 0.6) * fresnel * 1.5;
            base_color += corona_color;
            let r = (base_color.x.max(0.0).min(1.0) * 255.0) as u8;
            let g = (base_color.y.max(0.0).min(1.0) * 255.0) as u8;
            let bcol = (base_color.z.max(0.0).min(1.0) * 255.0) as u8;
            pixels[idx] = r;
            pixels[idx + 1] = g;
            pixels[idx + 2] = bcol;
            pixels[idx + 3] = 255;
        }
    }
    pixels
}
