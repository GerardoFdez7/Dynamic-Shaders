pub use crate::glsl::{VERTEX_SHADER, FRAGMENT_SHADER};
pub use crate::blit::{BLIT_VERTEX, BLIT_FRAGMENT};
pub use crate::software_renderer::render_cpu;
/// 
/// Este shader realiza:
/// 1. Transformación de vértices usando matrices MVP (Model-View-Projection)
/// 2. Distorsión de la superficie usando Simplex Noise 3D + tiempo
/// 3. Pasa normales y posiciones al fragment shader
/// 
/// Uniformes:
/// - model, view, projection: matrices de transformación
/// - time: tiempo en segundos para animación
pub const VERTEX_SHADER: &str = r#"
    #version 140

    in vec3 position;
    in vec3 normal;

    out vec3 v_normal;
    out vec3 v_position;
    out vec3 v_world_position;

    uniform mat4 model;
    uniform mat4 view;
    uniform mat4 projection;
    uniform float time;

    // ============================================================================
    // SIMPLEX NOISE 3D
    // Implementación basada en el algoritmo de Stefan Gustavson
    // ============================================================================
    
    vec3 mod289(vec3 x) {
        return x - floor(x * (1.0 / 289.0)) * 289.0;
    }

    vec4 mod289(vec4 x) {
        return x - floor(x * (1.0 / 289.0)) * 289.0;
    }

    vec4 permute(vec4 x) {
        return mod289(((x * 34.0) + 1.0) * x);
    }

    vec4 taylorInvSqrt(vec4 r) {
        return 1.79284291400159 - 0.85373472095314 * r;
    }

    float snoise(vec3 v) {
        const vec2 C = vec2(1.0/6.0, 1.0/3.0);
        const vec4 D = vec4(0.0, 0.5, 1.0, 2.0);

        // Primera esquina
        vec3 i  = floor(v + dot(v, C.yyy));
        vec3 x0 = v - i + dot(i, C.xxx);

        // Otras esquinas
        vec3 g = step(x0.yzx, x0.xyz);
        vec3 l = 1.0 - g;
        vec3 i1 = min(g.xyz, l.zxy);
        vec3 i2 = max(g.xyz, l.zxy);

        vec3 x1 = x0 - i1 + C.xxx;
        vec3 x2 = x0 - i2 + C.yyy;
        vec3 x3 = x0 - D.yyy;

        // Permutaciones
        i = mod289(i);
        vec4 p = permute(permute(permute(
                 i.z + vec4(0.0, i1.z, i2.z, 1.0))
               + i.y + vec4(0.0, i1.y, i2.y, 1.0))
               + i.x + vec4(0.0, i1.x, i2.x, 1.0));

        // Gradientes
        float n_ = 0.142857142857;
        vec3 ns = n_ * D.wyz - D.xzx;

        vec4 j = p - 49.0 * floor(p * ns.z * ns.z);

        vec4 x_ = floor(j * ns.z);
        vec4 y_ = floor(j - 7.0 * x_);

        vec4 x = x_ * ns.x + ns.yyyy;
        vec4 y = y_ * ns.x + ns.yyyy;
        vec4 h = 1.0 - abs(x) - abs(y);

        vec4 b0 = vec4(x.xy, y.xy);
        vec4 b1 = vec4(x.zw, y.zw);

        vec4 s0 = floor(b0) * 2.0 + 1.0;
        vec4 s1 = floor(b1) * 2.0 + 1.0;
        vec4 sh = -step(h, vec4(0.0));

        vec4 a0 = b0.xzyw + s0.xzyw * sh.xxyy;
        vec4 a1 = b1.xzyw + s1.xzyw * sh.zzww;

        vec3 p0 = vec3(a0.xy, h.x);
        vec3 p1 = vec3(a0.zw, h.y);
        vec3 p2 = vec3(a1.xy, h.z);
        vec3 p3 = vec3(a1.zw, h.w);

        // Normalizar gradientes
        vec4 norm = taylorInvSqrt(vec4(dot(p0,p0), dot(p1,p1), dot(p2,p2), dot(p3,p3)));
        p0 *= norm.x;
        p1 *= norm.y;
        p2 *= norm.z;
        p3 *= norm.w;

        // Mezclar contribuciones
        vec4 m = max(0.6 - vec4(dot(x0,x0), dot(x1,x1), dot(x2,x2), dot(x3,x3)), 0.0);
        m = m * m;
        return 42.0 * dot(m*m, vec4(dot(p0,x0), dot(p1,x1), dot(p2,x2), dot(p3,x3)));
    }

    // ============================================================================
    // DISTORSIÓN TURBULENTA
    // Combina múltiples octavas de ruido para crear turbulencia solar
    // ============================================================================
    float turbulence(vec3 p, float time_offset) {
        float sum = 0.0;
        float freq = 1.0;
        float amp = 1.0;
        
        for(int i = 0; i < 4; i++) {
            sum += abs(snoise(p * freq + vec3(time_offset))) * amp;
            freq *= 2.0;
            amp *= 0.5;
        }
        
        return sum;
    }

    void main() {
        // Posición en espacio mundial
        vec4 world_pos = model * vec4(position, 1.0);
        v_world_position = world_pos.xyz;
        
        // Calcular distorsión usando ruido
        // Parámetros ajustables:
        // - 0.3: escala del ruido (valores más altos = más detalle)
        // - time * 0.4: velocidad de animación
        // - 0.15: amplitud de la distorsión
        float noise_scale = 0.3;
        float time_speed = 0.4;
        float distortion_amplitude = 0.15;
        
        vec3 noise_pos = position * noise_scale + vec3(time * time_speed);
        float turbulent_noise = turbulence(noise_pos, time * 0.2);
        
        // Aplicar distorsión a lo largo de la normal
        vec3 distorted_position = position + normal * turbulent_noise * distortion_amplitude;
        
        // Transformaciones MVP con distorsión
        vec4 distorted_world = model * vec4(distorted_position, 1.0);
        gl_Position = projection * view * distorted_world;
        
        // Pasar datos al fragment shader
        v_normal = mat3(model) * normal;
        v_position = distorted_position;
    }
"#;

/// FRAGMENT SHADER
/// 
/// Este shader realiza:
/// 1. Cálculo de Perlin Noise multifrecuencia para patrones solares
/// 2. Emisión variable basada en intensidad del ruido
/// 3. Gradiente de color dinámico (negro -> rojo -> naranja -> amarillo -> blanco)
/// 4. Efectos de corona y flare en los bordes
/// 
/// Uniformes:
/// - time: tiempo en segundos
/// - camera_pos: posición de la cámara para efectos de fresnel
pub const FRAGMENT_SHADER: &str = r#"
    #version 140

    in vec3 v_normal;
    in vec3 v_position;
    in vec3 v_world_position;

    out vec4 color;

    uniform float time;
    uniform vec3 camera_pos;

    // ============================================================================
    // PERLIN NOISE 3D
    // Implementación clásica de Perlin Noise
    // ============================================================================
    
    vec3 mod289_p(vec3 x) {
        return x - floor(x * (1.0 / 289.0)) * 289.0;
    }

    vec4 mod289_p(vec4 x) {
        return x - floor(x * (1.0 / 289.0)) * 289.0;
    }

    vec4 permute_p(vec4 x) {
        return mod289_p(((x * 34.0) + 1.0) * x);
    }

    vec4 taylorInvSqrt_p(vec4 r) {
        return 1.79284291400159 - 0.85373472095314 * r;
    }

    vec3 fade(vec3 t) {
        return t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    }

    float perlin(vec3 P) {
        vec3 Pi0 = floor(P);
        vec3 Pi1 = Pi0 + vec3(1.0);
        Pi0 = mod289_p(Pi0);
        Pi1 = mod289_p(Pi1);
        vec3 Pf0 = fract(P);
        vec3 Pf1 = Pf0 - vec3(1.0);
        vec4 ix = vec4(Pi0.x, Pi1.x, Pi0.x, Pi1.x);
        vec4 iy = vec4(Pi0.yy, Pi1.yy);
        vec4 iz0 = Pi0.zzzz;
        vec4 iz1 = Pi1.zzzz;

        vec4 ixy = permute_p(permute_p(ix) + iy);
        vec4 ixy0 = permute_p(ixy + iz0);
        vec4 ixy1 = permute_p(ixy + iz1);

        vec4 gx0 = ixy0 * (1.0 / 7.0);
        vec4 gy0 = fract(floor(gx0) * (1.0 / 7.0)) - 0.5;
        gx0 = fract(gx0);
        vec4 gz0 = vec4(0.5) - abs(gx0) - abs(gy0);
        vec4 sz0 = step(gz0, vec4(0.0));
        gx0 -= sz0 * (step(0.0, gx0) - 0.5);
        gy0 -= sz0 * (step(0.0, gy0) - 0.5);

        vec4 gx1 = ixy1 * (1.0 / 7.0);
        vec4 gy1 = fract(floor(gx1) * (1.0 / 7.0)) - 0.5;
        gx1 = fract(gx1);
        vec4 gz1 = vec4(0.5) - abs(gx1) - abs(gy1);
        vec4 sz1 = step(gz1, vec4(0.0));
        gx1 -= sz1 * (step(0.0, gx1) - 0.5);
        gy1 -= sz1 * (step(0.0, gy1) - 0.5);

        vec3 g000 = vec3(gx0.x, gy0.x, gz0.x);
        vec3 g100 = vec3(gx0.y, gy0.y, gz0.y);
        vec3 g010 = vec3(gx0.z, gy0.z, gz0.z);
        vec3 g110 = vec3(gx0.w, gy0.w, gz0.w);
        vec3 g001 = vec3(gx1.x, gy1.x, gz1.x);
        vec3 g101 = vec3(gx1.y, gy1.y, gz1.y);
        vec3 g011 = vec3(gx1.z, gy1.z, gz1.z);
        vec3 g111 = vec3(gx1.w, gy1.w, gz1.w);

        vec4 norm0 = taylorInvSqrt_p(vec4(dot(g000, g000), dot(g010, g010), dot(g100, g100), dot(g110, g110)));
        g000 *= norm0.x;
        g010 *= norm0.y;
        g100 *= norm0.z;
        g110 *= norm0.w;
        vec4 norm1 = taylorInvSqrt_p(vec4(dot(g001, g001), dot(g011, g011), dot(g101, g101), dot(g111, g111)));
        g001 *= norm1.x;
        g011 *= norm1.y;
        g101 *= norm1.z;
        g111 *= norm1.w;

        float n000 = dot(g000, Pf0);
        float n100 = dot(g100, vec3(Pf1.x, Pf0.yz));
        float n010 = dot(g010, vec3(Pf0.x, Pf1.y, Pf0.z));
        float n110 = dot(g110, vec3(Pf1.xy, Pf0.z));
        float n001 = dot(g001, vec3(Pf0.xy, Pf1.z));
        float n101 = dot(g101, vec3(Pf1.x, Pf0.y, Pf1.z));
        float n011 = dot(g011, vec3(Pf0.x, Pf1.yz));
        float n111 = dot(g111, Pf1);

        vec3 fade_xyz = fade(Pf0);
        vec4 n_z = mix(vec4(n000, n100, n010, n110), vec4(n001, n101, n011, n111), fade_xyz.z);
        vec2 n_yz = mix(n_z.xy, n_z.zw, fade_xyz.y);
        float n_xyz = mix(n_yz.x, n_yz.y, fade_xyz.x);
        return 2.2 * n_xyz;
    }

    // ============================================================================
    // FRACTAL BROWNIAN MOTION (FBM)
    // Combina múltiples octavas de Perlin noise para crear patrones complejos
    // ============================================================================
    float fbm(vec3 p) {
        float sum = 0.0;
        float freq = 1.0;
        float amp = 0.5;
        
        // 5 octavas para alta complejidad
        for(int i = 0; i < 5; i++) {
            sum += perlin(p * freq) * amp;
            freq *= 2.0;
            amp *= 0.5;
        }
        
        return sum;
    }

    // ============================================================================
    // CELLULAR NOISE (WORLEY NOISE)
    // Crea patrones celulares para simular manchas solares
    // ============================================================================
    float cellular(vec3 p) {
        vec3 i = floor(p);
        vec3 f = fract(p);
        
        float min_dist = 1.0;
        
        for(int x = -1; x <= 1; x++) {
            for(int y = -1; y <= 1; y++) {
                for(int z = -1; z <= 1; z++) {
                    vec3 neighbor = vec3(float(x), float(y), float(z));
                    vec3 point = neighbor + vec3(
                        fract(sin(dot(i + neighbor, vec3(12.9898, 78.233, 45.164))) * 43758.5453),
                        fract(sin(dot(i + neighbor, vec3(93.9898, 67.345, 11.135))) * 43758.5453),
                        fract(sin(dot(i + neighbor, vec3(34.2345, 89.234, 73.127))) * 43758.5453)
                    );
                    
                    vec3 diff = neighbor + point - f;
                    float dist = length(diff);
                    min_dist = min(min_dist, dist);
                }
            }
        }
        
        return min_dist;
    }

    // ============================================================================
    // GRADIENTE DE COLOR BASADO EN TEMPERATURA
    // Simula el espectro de emisión de un cuerpo negro
    // Negro -> Rojo oscuro -> Rojo -> Naranja -> Amarillo -> Blanco
    // ============================================================================
    vec3 temperatureGradient(float t) {
        // Asegurar que t esté en [0, 1]
        t = clamp(t, 0.0, 1.0);
        
        vec3 color;
        
        if(t < 0.2) {
            // Negro a rojo oscuro
            float local_t = t / 0.2;
            color = mix(vec3(0.05, 0.0, 0.0), vec3(0.5, 0.0, 0.0), local_t);
        }
        else if(t < 0.4) {
            // Rojo oscuro a rojo brillante
            float local_t = (t - 0.2) / 0.2;
            color = mix(vec3(0.5, 0.0, 0.0), vec3(1.0, 0.0, 0.0), local_t);
        }
        else if(t < 0.6) {
            // Rojo a naranja
            float local_t = (t - 0.4) / 0.2;
            color = mix(vec3(1.0, 0.0, 0.0), vec3(1.0, 0.5, 0.0), local_t);
        }
        else if(t < 0.8) {
            // Naranja a amarillo
            float local_t = (t - 0.6) / 0.2;
            color = mix(vec3(1.0, 0.5, 0.0), vec3(1.0, 1.0, 0.0), local_t);
        }
        else {
            // Amarillo a blanco brillante
            float local_t = (t - 0.8) / 0.2;
            color = mix(vec3(1.0, 1.0, 0.0), vec3(1.0, 1.0, 1.0), local_t);
        }
        
        return color;
    }

    void main() {
        vec3 normal = normalize(v_normal);
        
        // ========================================================================
        // CAPA 1: ACTIVIDAD SOLAR BASE (Perlin FBM)
        // Parámetros ajustables para controlar la apariencia
        // ========================================================================
        float base_scale = 2.0;          // Escala del ruido base
        float base_time_speed = 0.3;     // Velocidad de animación base
        
        vec3 noise_pos_base = v_position * base_scale + vec3(time * base_time_speed);
        float base_activity = fbm(noise_pos_base);
        base_activity = (base_activity + 1.0) * 0.5; // Normalizar a [0, 1]
        
        // ========================================================================
        // CAPA 2: TURBULENCIA SOLAR (Simplex con más detalle)
        // ========================================================================
        float turb_scale = 3.5;
        float turb_time_speed = 0.5;
        
        vec3 noise_pos_turb = v_position * turb_scale + vec3(time * turb_time_speed, time * 0.3, 0.0);
        float turbulence = abs(perlin(noise_pos_turb));
        
        // ========================================================================
        // CAPA 3: MANCHAS SOLARES (Cellular Noise)
        // ========================================================================
        float spot_scale = 1.5;
        vec3 noise_pos_spot = v_position * spot_scale + vec3(0.0, time * 0.1, 0.0);
        float spots = cellular(noise_pos_spot);
        spots = 1.0 - spots; // Invertir para que las manchas sean oscuras
        
        // ========================================================================
        // COMBINAR CAPAS DE RUIDO
        // ========================================================================
        float combined_noise = base_activity * 0.5 + turbulence * 0.3 + spots * 0.2;
        
        // Añadir pulsación global suave
        float pulse = sin(time * 1.5) * 0.5 + 0.5;
        combined_noise += pulse * 0.15;
        
        // ========================================================================
        // EFECTO FRESNEL (Corona/Flare en los bordes)
        // ========================================================================
        vec3 view_dir = normalize(camera_pos - v_world_position);
        float fresnel = pow(1.0 - abs(dot(normal, view_dir)), 3.0);
        
        // Intensificar corona con el tiempo
        float corona_intensity = 1.0 + fresnel * 2.5;
        combined_noise *= corona_intensity;
        
        // ========================================================================
        // EMISIÓN VARIABLE - Calcular intensidad final
        // ========================================================================
        float intensity = clamp(combined_noise, 0.0, 1.5);
        
        // Añadir picos de energía aleatorios
        float energy_spike = perlin(v_position * 8.0 + vec3(time * 2.0));
        energy_spike = smoothstep(0.4, 0.6, energy_spike);
        intensity += energy_spike * 0.3;
        
        // ========================================================================
        // APLICAR GRADIENTE DE TEMPERATURA
        // ========================================================================
        vec3 base_color = temperatureGradient(intensity * 0.7);
        
        // Aumentar brillo en áreas de alta intensidad
        float brightness = 1.0 + intensity * 1.5;
        base_color *= brightness;
        
        // Añadir resplandor extra en la corona
        vec3 corona_color = vec3(1.0, 0.9, 0.6) * fresnel * 1.5;
        base_color += corona_color;
        
        // ========================================================================
        // COLOR FINAL
        // ========================================================================
        color = vec4(base_color, 1.0);
    }
"#;
