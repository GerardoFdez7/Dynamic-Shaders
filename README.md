# Dynamic Star Shader - Rust OpenGL

Este proyecto implementa una estrella/sol animado usando **Rust**, **OpenGL** y **shaders GLSL** con funciones de ruido avanzadas.

<div align="center">
  <img src="gif.gif" alt="Demo del Shader Dinámico">
</div>

## 📋 Requisitos del Sistema

- **Rust** 1.70 o superior
- **OpenGL** 3.3 o superior
- Sistema operativo: Windows, Linux o macOS

---

## 🚀 Instalación y Ejecución

### 1. Clonar o preparar el proyecto

```powershell
cd c:\Users\Gerardo\Documents\Programación\Rust\Dynamic-Shaders
```

### 2. Compilar el proyecto

```powershell
cargo build --release
```

### 3. Ejecutar

```powershell
cargo run --release
```

La aplicación abrirá una ventana de 1024x768 mostrando la estrella animada.

---

## 🎨 Estructura del Proyecto

```
Dynamic-Shaders/
├── Cargo.toml              # Configuración y dependencias
├── src/
│   ├── main.rs            # Loop principal y configuración OpenGL
│   ├── sphere.rs          # Generación procedural de la esfera
│   └── shaders.rs         # Código GLSL de vertex y fragment shaders
└── README.md              # Este archivo
```

---

## 🔧 Documentación de Shaders

### **VERTEX SHADER** (`shaders.rs`)

#### Uniformes:

| Uniforme     | Tipo    | Descripción                         |
| ------------ | ------- | ----------------------------------- |
| `model`      | `mat4`  | Matriz de transformación del modelo |
| `view`       | `mat4`  | Matriz de vista de la cámara        |
| `projection` | `mat4`  | Matriz de proyección perspectiva    |
| `time`       | `float` | Tiempo transcurrido en segundos     |

#### Funciones de Ruido:

**1. Simplex Noise 3D** (`snoise(vec3 v)`)

- **Entrada**: Coordenadas 3D en espacio de ruido
- **Salida**: Valor de ruido en rango aproximado [-1, 1]
- **Uso**: Base para la distorsión de superficie
- Basado en el algoritmo de Stefan Gustavson (más eficiente que Perlin clásico)

**2. Turbulencia** (`turbulence(vec3 p, float time_offset)`)

- **Entrada**:
  - `p`: Posición 3D
  - `time_offset`: Desplazamiento temporal para animación
- **Salida**: Suma de 4 octavas de ruido absoluto
- **Parámetros configurables**:
  - Frecuencia inicial: `1.0`
  - Amplitud inicial: `1.0`
  - Octavas: `4`
  - Factor de frecuencia: `2.0` (cada octava duplica la frecuencia)
  - Factor de amplitud: `0.5` (cada octava reduce amplitud a la mitad)

#### Proceso de Distorsión:

```glsl
// Parámetros ajustables
float noise_scale = 0.3;              // Escala espacial del ruido
float time_speed = 0.4;               // Velocidad de animación
float distortion_amplitude = 0.15;    // Amplitud del desplazamiento

// Calcular ruido con animación temporal
vec3 noise_pos = position * noise_scale + vec3(time * time_speed);
float turbulent_noise = turbulence(noise_pos, time * 0.2);

// Desplazar vértices a lo largo de la normal
vec3 distorted_position = position + normal * turbulent_noise * distortion_amplitude;
```

---

### **FRAGMENT SHADER** (`shaders.rs`)

#### Uniformes:

| Uniforme     | Tipo    | Descripción                              |
| ------------ | ------- | ---------------------------------------- |
| `time`       | `float` | Tiempo transcurrido en segundos          |
| `camera_pos` | `vec3`  | Posición de la cámara en espacio mundial |

#### Funciones de Ruido:

**1. Perlin Noise 3D** (`perlin(vec3 P)`)

- **Entrada**: Coordenadas 3D
- **Salida**: Valor de ruido en rango aproximado [-1, 1]
- **Uso**: Patrones de actividad solar base
- Implementación clásica con interpolación suave (fade function)

**2. Fractal Brownian Motion** (`fbm(vec3 p)`)

- **Entrada**: Posición 3D
- **Salida**: Suma ponderada de 5 octavas de Perlin noise
- **Parámetros**:
  - Octavas: `5`
  - Frecuencia inicial: `1.0`
  - Amplitud inicial: `0.5`
  - Lacunaridad: `2.0` (multiplicador de frecuencia)
  - Ganancia: `0.5` (multiplicador de amplitud)
- **Uso**: Crear patrones complejos y naturales de turbulencia solar

**3. Cellular Noise / Worley Noise** (`cellular(vec3 p)`)

- **Entrada**: Posición 3D
- **Salida**: Distancia al punto celular más cercano [0, 1]
- **Algoritmo**:
  - Divide el espacio en celdas 3D
  - Coloca un punto aleatorio en cada celda
  - Retorna la distancia al punto más cercano
- **Uso**: Simular manchas solares (regiones oscuras)
- **Búsqueda**: 3×3×3 vecindad (27 celdas)

#### Sistema de Capas de Ruido:

El shader combina **3 capas** de ruido para crear complejidad visual:

```glsl
// CAPA 1: Actividad solar base (50% peso)
float base_scale = 2.0;
float base_time_speed = 0.3;
float base_activity = fbm(v_position * base_scale + vec3(time * base_time_speed));

// CAPA 2: Turbulencia (30% peso)
float turb_scale = 3.5;
float turb_time_speed = 0.5;
float turbulence = abs(perlin(v_position * turb_scale + vec3(time * turb_time_speed)));

// CAPA 3: Manchas solares (20% peso)
float spot_scale = 1.5;
float spots = cellular(v_position * spot_scale + vec3(0.0, time * 0.1, 0.0));
spots = 1.0 - spots; // Invertir para manchas oscuras

// Combinar
float combined_noise = base_activity * 0.5 + turbulence * 0.3 + spots * 0.2;
```

#### Gradiente de Temperatura (`temperatureGradient(float t)`)

Simula el **espectro de emisión de cuerpo negro** (escala de temperatura):

| Rango     | Color                        | Temperatura Simulada |
| --------- | ---------------------------- | -------------------- |
| 0.0 - 0.2 | Negro → Rojo oscuro          | ~1000K - 2000K       |
| 0.2 - 0.4 | Rojo oscuro → Rojo brillante | ~2000K - 3500K       |
| 0.4 - 0.6 | Rojo → Naranja               | ~3500K - 4500K       |
| 0.6 - 0.8 | Naranja → Amarillo           | ~4500K - 5500K       |
| 0.8 - 1.0 | Amarillo → Blanco            | ~5500K - 7000K+      |

**Entrada**: Intensidad normalizada [0, 1]  
**Salida**: Color RGB basado en temperatura

#### Emisión Variable:

```glsl
// Pulsación global suave
float pulse = sin(time * 1.5) * 0.5 + 0.5;
combined_noise += pulse * 0.15;

// Picos de energía aleatorios
float energy_spike = perlin(v_position * 8.0 + vec3(time * 2.0));
energy_spike = smoothstep(0.4, 0.6, energy_spike);
intensity += energy_spike * 0.3;
```

#### Efecto Corona (Fresnel):

```glsl
// Calcular ángulo de visión
vec3 view_dir = normalize(camera_pos - v_world_position);
float fresnel = pow(1.0 - abs(dot(normal, view_dir)), 3.0);

// Intensificar en los bordes
float corona_intensity = 1.0 + fresnel * 2.5;

// Color de corona
vec3 corona_color = vec3(1.0, 0.9, 0.6) * fresnel * 1.5;
```

---

## 🎯 Parámetros Ajustables

Para modificar la apariencia de la estrella, edita los siguientes valores en `src/shaders.rs`:

### Vertex Shader:

```glsl
// En turbulence():
float noise_scale = 0.3;              // ↑ más detalle, ↓ menos detalle
float time_speed = 0.4;               // ↑ más rápido, ↓ más lento
float distortion_amplitude = 0.15;    // ↑ más distorsión, ↓ más suave
```

### Fragment Shader:

```glsl
// CAPA 1: Actividad base
float base_scale = 2.0;               // Tamaño de patrones base
float base_time_speed = 0.3;          // Velocidad de evolución

// CAPA 2: Turbulencia
float turb_scale = 3.5;               // Frecuencia de turbulencia
float turb_time_speed = 0.5;          // Velocidad de turbulencia

// CAPA 3: Manchas solares
float spot_scale = 1.5;               // Tamaño de manchas

// Pulsación
float pulse = sin(time * 1.5);        // Frecuencia de pulsación (1.5 Hz)

// Corona
float fresnel = pow(..., 3.0);        // Potencia de efecto fresnel
```

---

## 📊 Evaluación de Criterios

| Criterio                              | Implementación                                                         |
| ------------------------------------- | ---------------------------------------------------------------------- |
| **Creatividad visual y realismo**     | ✅ Combinación de 3 tipos de ruido + gradiente de temperatura + corona |
| **Complejidad del shader**            | ✅ Perlin FBM (5 octavas) + Simplex + Cellular + múltiples capas       |
| **Tiempo y animación continua**       | ✅ `uniform float time` con animación cíclica infinita                 |
| **Uso de funciones de ruido**         | ✅ Perlin, Simplex y Cellular con parámetros ajustables                |
| **Emisión variable**                  | ✅ Pulsación global + picos de energía aleatorios                      |
| **Distorsión/flare en Vertex Shader** | ✅ Turbulencia multi-octava desplazando vértices + efecto fresnel      |
| **Gradiente dinámico de color**       | ✅ 5 rangos de temperatura (negro→blanco) basados en intensidad        |
| **Documentación**                     | ✅ README completo con explicación de uniformes y funciones            |
