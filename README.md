# Dynamic Star Shader - Rust Software Renderer

Este proyecto implementa una estrella/sol animado con **renderizado por software** en **Rust**. La **GPU** se usa únicamente para presentar la imagen final en la ventana mediante un blit a pantalla completa; el efecto visual no se ejecuta en shaders en la GPU.

<div align="center">
  <img src="sol.gif" alt="Demo del Shader Dinámico">
</div>

## 📋 Requisitos del Sistema

- **Rust** 1.70 o superior
- **OpenGL** 3.3 o superior (solo para crear ventana y presentar la textura)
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
├── Cargo.toml                 # Configuración y dependencias
├── src/
│   ├── main.rs               # Loop principal y presentación (blit)
│   ├── software_renderer.rs  # Renderizado por software y shading
│   ├── blit.rs               # Shaders mínimos de presentación (quad pantalla)
│   ├── shaders.rs            # Reexports para compatibilidad
│   └── sphere.rs             # Generación procedural (no utilizada actualmente)
└── README.md                 # Este archivo
```

---

## 🔧 Renderizado por Software

### Flujo de render

- Generación por píxel del color usando ray casting hacia una esfera y shading con ruido.
- Reconstrucción del rayo de cámara a partir de `model`, `view` y `projection`.
- Intersección analítica con esfera unitaria y cálculo de normal.
- Cálculo de ruido procedimental y efectos (pulsación, picos de energía, corona/fresnel).
- Empaquetado en `Vec<u8>` RGBA y presentación como textura en la ventana.

### Implementación principal

- Función: `render_cpu(...)` en `src/software_renderer.rs:106`.
- Uso en el loop de ventana: `src/main.rs:86`.
- Presentación con quad de pantalla y shaders mínimos: `src/blit.rs:1`.

### Funciones de ruido y efectos

- Perlin 3D + FBM (5 octavas): `src/software_renderer.rs:20`, `src/software_renderer.rs:52`.
- Cellular/Worley: `src/software_renderer.rs:64`.
- Gradiente de temperatura: `src/software_renderer.rs:86`.
- Fresnel/corona y pulsación temporal: `src/software_renderer.rs:157` y `src/software_renderer.rs:165`.

## 🎯 Parámetros Ajustables

- `base_scale`, `base_time_speed`: controlan la actividad base del ruido.
- `cellular_scale`: controla tamaño/contraste de manchas.
- Pulsación y picos de energía: controlan la emisión variable.

Estos parámetros están definidos dentro de `render_cpu(...)` y funciones auxiliares en `src/software_renderer.rs`.

---

## 📊 Evaluación de Criterios

| Criterio                                   | Implementación                                                                |
| ------------------------------------------ | ----------------------------------------------------------------------------- |
| **Renderizado verdaderamente en software** | ✅ Shading y geometría en CPU (`render_cpu`), GPU solo para presentar textura |
| **Creatividad visual y realismo**          | ✅ Perlin + FBM + Cellular + gradiente de temperatura + corona/fresnel        |
| **Animación continua**                     | ✅ Tiempo y pulsación integrados en el cálculo de ruido                       |
| **Parámetros ajustables**                  | ✅ Variables en `software_renderer.rs` para controlar apariencia              |
| **Modularización**                         | ✅ Separación en `software_renderer.rs`, `blit.rs`, `glsl.rs`, `shaders.rs`   |
