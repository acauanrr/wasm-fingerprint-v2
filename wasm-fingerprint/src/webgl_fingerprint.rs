use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{
    HtmlCanvasElement, WebGlRenderingContext, WebGl2RenderingContext,
    WebGlProgram, WebGlShader
};
use serde::{Serialize, Deserialize};
use crate::dom_utils::get_document;

// Constantes para os parâmetros WebGL
const UNMASKED_VENDOR_WEBGL: u32 = 0x9245;
const UNMASKED_RENDERER_WEBGL: u32 = 0x9246;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WebGLFingerprintInfo {
    pub version: String,
    pub vendor: String,
    pub renderer: String,
    pub extensions: Vec<String>,
    pub max_texture_size: i32,
    pub max_viewport_width: i32,
    pub max_viewport_height: i32,
    pub vertex_precision: i32,
    pub fragment_precision: i32,
    pub shading_language_version: String,
    pub render_hash: String,
}

/// Função exportada para JavaScript - WebGL Fingerprinting
#[wasm_bindgen]
pub fn get_webgl_fingerprint() -> Result<JsValue, JsValue> {
    let info = WebGLFingerprint::collect()?;
    Ok(serde_wasm_bindgen::to_value(&info)?)
}

pub struct WebGLFingerprint;

impl WebGLFingerprint {
    pub fn collect() -> Result<WebGLFingerprintInfo, JsValue> {
        let document = get_document()?;

        let canvas = document.create_element("canvas")?
            .dyn_into::<HtmlCanvasElement>()?;

        canvas.set_width(256);
        canvas.set_height(256);

        // Tentar WebGL2 primeiro, fallback para WebGL1
        // Tentar WebGL2
        if let Ok(Some(context)) = canvas.get_context("webgl2") {
            if let Ok(gl) = context.dyn_into::<WebGl2RenderingContext>() {
                return Self::collect_webgl2_info(&gl);
            }
        }

        // Fallback para WebGL1
        if let Ok(Some(context)) = canvas.get_context("webgl") {
            if let Ok(gl) = context.dyn_into::<WebGlRenderingContext>() {
                return Self::collect_webgl1_info(&gl);
            }
        }

        Err(JsValue::from_str("WebGL não suportado"))
    }

    fn collect_webgl1_info(gl: &WebGlRenderingContext) -> Result<WebGLFingerprintInfo, JsValue> {
        // Vendor and renderer
        let (vendor, renderer) = match gl.get_extension("WEBGL_debug_renderer_info")? {
            Some(_) => {
                let v = gl.get_parameter(UNMASKED_VENDOR_WEBGL)?
                    .as_string().unwrap_or_else(|| "Unknown".to_string());
                let r = gl.get_parameter(UNMASKED_RENDERER_WEBGL)?
                    .as_string().unwrap_or_else(|| "Unknown".to_string());
                (v, r)
            },
            None => {
                let v = gl.get_parameter(WebGlRenderingContext::VENDOR)?
                    .as_string().unwrap_or_else(|| "Unknown".to_string());
                let r = gl.get_parameter(WebGlRenderingContext::RENDERER)?
                    .as_string().unwrap_or_else(|| "Unknown".to_string());
                (v, r)
            }
        };

        // Extensions
        let extensions: Vec<String> = gl.get_supported_extensions()
            .map(|arr| {
                let mut exts = Vec::new();
                for i in 0..arr.length() {
                    if let Some(ext) = arr.get(i).as_string() {
                        exts.push(ext);
                    }
                }
                exts
            })
            .unwrap_or_default();

        // Max texture size
        let max_texture_size = gl.get_parameter(WebGlRenderingContext::MAX_TEXTURE_SIZE)?
            .as_f64().unwrap_or(0.0) as i32;

        // Max viewport
        let max_viewport = gl.get_parameter(WebGlRenderingContext::MAX_VIEWPORT_DIMS)?;
        let (max_vp_w, max_vp_h) = if let Some(arr) = max_viewport.dyn_ref::<js_sys::Array>() {
            (
                arr.get(0).as_f64().unwrap_or(0.0) as i32,
                arr.get(1).as_f64().unwrap_or(0.0) as i32
            )
        } else {
            (0, 0)
        };

        // Shader precision
        let vertex_precision = gl.get_shader_precision_format(
            WebGlRenderingContext::VERTEX_SHADER,
            WebGlRenderingContext::HIGH_FLOAT
        ).map(|p| p.precision()).unwrap_or(0);

        let fragment_precision = gl.get_shader_precision_format(
            WebGlRenderingContext::FRAGMENT_SHADER,
            WebGlRenderingContext::HIGH_FLOAT
        ).map(|p| p.precision()).unwrap_or(0);

        // Shading language version
        let shading_language_version = gl.get_parameter(WebGlRenderingContext::SHADING_LANGUAGE_VERSION)?
            .as_string().unwrap_or_else(|| "Unknown".to_string());

        // Render test scene
        let render_hash = Self::render_test_scene(&gl)?;

        Ok(WebGLFingerprintInfo {
            version: "WebGL 1.0".to_string(),
            vendor,
            renderer,
            extensions,
            max_texture_size,
            max_viewport_width: max_vp_w,
            max_viewport_height: max_vp_h,
            vertex_precision,
            fragment_precision,
            shading_language_version,
            render_hash,
        })
    }

    fn render_test_scene(gl: &WebGlRenderingContext) -> Result<String, JsValue> {
        // Vertex shader
        let vert_shader = Self::compile_shader(
            &gl,
            WebGlRenderingContext::VERTEX_SHADER,
            r#"
            attribute vec2 aVertexPosition;
            uniform mat4 uModelViewMatrix;
            uniform mat4 uProjectionMatrix;
            varying highp vec2 vTextureCoord;

            void main(void) {
                gl_Position = uProjectionMatrix * uModelViewMatrix * vec4(aVertexPosition, 0.0, 1.0);
                vTextureCoord = aVertexPosition;
            }
            "#,
        )?;

        // Fragment shader with precision-dependent calculations
        let frag_shader = Self::compile_shader(
            &gl,
            WebGlRenderingContext::FRAGMENT_SHADER,
            r#"
            precision mediump float;
            varying highp vec2 vTextureCoord;
            uniform float uTime;

            void main(void) {
                float r = abs(sin(vTextureCoord.x * 10.0 + uTime));
                float g = abs(cos(vTextureCoord.y * 10.0 + uTime));
                float b = abs(sin((vTextureCoord.x + vTextureCoord.y) * 5.0));
                gl_FragColor = vec4(r, g, b, 1.0);
            }
            "#,
        )?;

        let program = Self::link_program(&gl, &vert_shader, &frag_shader)?;
        gl.use_program(Some(&program));

        // Create vertex buffer
        let vertices: [f32; 8] = [
            -1.0, -1.0,
             1.0, -1.0,
            -1.0,  1.0,
             1.0,  1.0,
        ];

        let vertex_buffer = gl.create_buffer().ok_or("Failed to create buffer")?;
        gl.bind_buffer(WebGlRenderingContext::ARRAY_BUFFER, Some(&vertex_buffer));

        unsafe {
            let vert_array = js_sys::Float32Array::view(&vertices);
            gl.buffer_data_with_array_buffer_view(
                WebGlRenderingContext::ARRAY_BUFFER,
                &vert_array,
                WebGlRenderingContext::STATIC_DRAW,
            );
        }

        // Set up attributes and uniforms
        let position_attr = gl.get_attrib_location(&program, "aVertexPosition") as u32;
        gl.vertex_attrib_pointer_with_i32(
            position_attr, 2, WebGlRenderingContext::FLOAT, false, 0, 0
        );
        gl.enable_vertex_attrib_array(position_attr);

        // Clear and draw
        gl.clear_color(0.0, 0.0, 0.0, 1.0);
        gl.clear(WebGlRenderingContext::COLOR_BUFFER_BIT);
        gl.draw_arrays(WebGlRenderingContext::TRIANGLE_STRIP, 0, 4);

        // Read pixels for fingerprinting
        let mut pixels = vec![0u8; 4 * 16 * 16]; // Sample 16x16 region
        gl.read_pixels_with_opt_u8_array(
            120, 120, 16, 16,
            WebGlRenderingContext::RGBA,
            WebGlRenderingContext::UNSIGNED_BYTE,
            Some(&mut pixels),
        )?;

        // Convert pixels to hash-like string
        let pixel_hash = pixels.iter()
            .take(64)
            .map(|p| format!("{:02x}", p))
            .collect::<String>();

        Ok(pixel_hash)
    }

    fn collect_webgl2_info(gl: &WebGl2RenderingContext) -> Result<WebGLFingerprintInfo, JsValue> {
        // Vendor and renderer
        let (vendor, renderer) = match gl.get_extension("WEBGL_debug_renderer_info")? {
            Some(_) => {
                let v = gl.get_parameter(UNMASKED_VENDOR_WEBGL)?
                    .as_string().unwrap_or_else(|| "Unknown".to_string());
                let r = gl.get_parameter(UNMASKED_RENDERER_WEBGL)?
                    .as_string().unwrap_or_else(|| "Unknown".to_string());
                (v, r)
            },
            None => {
                let v = gl.get_parameter(WebGl2RenderingContext::VENDOR)?
                    .as_string().unwrap_or_else(|| "Unknown".to_string());
                let r = gl.get_parameter(WebGl2RenderingContext::RENDERER)?
                    .as_string().unwrap_or_else(|| "Unknown".to_string());
                (v, r)
            }
        };

        // Extensions
        let extensions: Vec<String> = gl.get_supported_extensions()
            .map(|arr| {
                let mut exts = Vec::new();
                for i in 0..arr.length() {
                    if let Some(ext) = arr.get(i).as_string() {
                        exts.push(ext);
                    }
                }
                exts
            })
            .unwrap_or_default();

        // Max texture size
        let max_texture_size = gl.get_parameter(WebGl2RenderingContext::MAX_TEXTURE_SIZE)?
            .as_f64().unwrap_or(0.0) as i32;

        // Max viewport
        let max_viewport = gl.get_parameter(WebGl2RenderingContext::MAX_VIEWPORT_DIMS)?;
        let (max_vp_w, max_vp_h) = if let Some(arr) = max_viewport.dyn_ref::<js_sys::Array>() {
            (
                arr.get(0).as_f64().unwrap_or(0.0) as i32,
                arr.get(1).as_f64().unwrap_or(0.0) as i32
            )
        } else {
            (0, 0)
        };

        // Shader precision
        let vertex_precision = gl.get_shader_precision_format(
            WebGl2RenderingContext::VERTEX_SHADER,
            WebGl2RenderingContext::HIGH_FLOAT
        ).map(|p| p.precision()).unwrap_or(0);

        let fragment_precision = gl.get_shader_precision_format(
            WebGl2RenderingContext::FRAGMENT_SHADER,
            WebGl2RenderingContext::HIGH_FLOAT
        ).map(|p| p.precision()).unwrap_or(0);

        // Shading language version
        let shading_language_version = gl.get_parameter(WebGl2RenderingContext::SHADING_LANGUAGE_VERSION)?
            .as_string().unwrap_or_else(|| "Unknown".to_string());

        // Render test scene
        let render_hash = Self::render_test_scene_gl2(&gl)?;

        Ok(WebGLFingerprintInfo {
            version: "WebGL 2.0".to_string(),
            vendor,
            renderer,
            extensions,
            max_texture_size,
            max_viewport_width: max_vp_w,
            max_viewport_height: max_vp_h,
            vertex_precision,
            fragment_precision,
            shading_language_version,
            render_hash,
        })
    }


    fn compile_shader(
        gl: &WebGlRenderingContext,
        shader_type: u32,
        source: &str,
    ) -> Result<WebGlShader, JsValue> {
        let shader = gl
            .create_shader(shader_type)
            .ok_or("Unable to create shader")?;

        gl.shader_source(&shader, source);
        gl.compile_shader(&shader);

        if gl.get_shader_parameter(&shader, WebGlRenderingContext::COMPILE_STATUS)
            .as_bool()
            .unwrap_or(false)
        {
            Ok(shader)
        } else {
            Err(JsValue::from_str(
                &gl.get_shader_info_log(&shader)
                    .unwrap_or_else(|| "Unknown error".to_string()),
            ))
        }
    }

    fn link_program(
        gl: &WebGlRenderingContext,
        vert_shader: &WebGlShader,
        frag_shader: &WebGlShader,
    ) -> Result<WebGlProgram, JsValue> {
        let program = gl
            .create_program()
            .ok_or("Unable to create program")?;

        gl.attach_shader(&program, vert_shader);
        gl.attach_shader(&program, frag_shader);
        gl.link_program(&program);

        if gl.get_program_parameter(&program, WebGlRenderingContext::LINK_STATUS)
            .as_bool()
            .unwrap_or(false)
        {
            Ok(program)
        } else {
            Err(JsValue::from_str(
                &gl.get_program_info_log(&program)
                    .unwrap_or_else(|| "Unknown error".to_string()),
            ))
        }
    }

    // Helper functions for WebGL2
    fn compile_shader_gl2(
        gl: &WebGl2RenderingContext,
        shader_type: u32,
        source: &str,
    ) -> Result<WebGlShader, JsValue> {
        let shader = gl
            .create_shader(shader_type)
            .ok_or("Unable to create shader")?;

        gl.shader_source(&shader, source);
        gl.compile_shader(&shader);

        if gl.get_shader_parameter(&shader, WebGl2RenderingContext::COMPILE_STATUS)
            .as_bool()
            .unwrap_or(false)
        {
            Ok(shader)
        } else {
            Err(JsValue::from_str(
                &gl.get_shader_info_log(&shader)
                    .unwrap_or_else(|| "Unknown error".to_string()),
            ))
        }
    }

    fn link_program_gl2(
        gl: &WebGl2RenderingContext,
        vert_shader: &WebGlShader,
        frag_shader: &WebGlShader,
    ) -> Result<WebGlProgram, JsValue> {
        let program = gl
            .create_program()
            .ok_or("Unable to create program")?;

        gl.attach_shader(&program, vert_shader);
        gl.attach_shader(&program, frag_shader);
        gl.link_program(&program);

        if gl.get_program_parameter(&program, WebGl2RenderingContext::LINK_STATUS)
            .as_bool()
            .unwrap_or(false)
        {
            Ok(program)
        } else {
            Err(JsValue::from_str(
                &gl.get_program_info_log(&program)
                    .unwrap_or_else(|| "Unknown error".to_string()),
            ))
        }
    }

    fn render_test_scene_gl2(gl: &WebGl2RenderingContext) -> Result<String, JsValue> {
        // Use WebGL2-specific shaders with version declaration
        let vert_shader = Self::compile_shader_gl2(
            &gl,
            WebGl2RenderingContext::VERTEX_SHADER,
            r#"#version 300 es
            in vec2 aVertexPosition;
            uniform mat4 uModelViewMatrix;
            uniform mat4 uProjectionMatrix;
            out highp vec2 vTextureCoord;

            void main(void) {
                gl_Position = uProjectionMatrix * uModelViewMatrix * vec4(aVertexPosition, 0.0, 1.0);
                vTextureCoord = aVertexPosition;
            }
            "#,
        )?;

        let frag_shader = Self::compile_shader_gl2(
            &gl,
            WebGl2RenderingContext::FRAGMENT_SHADER,
            r#"#version 300 es
            precision mediump float;
            in highp vec2 vTextureCoord;
            uniform float uTime;
            out vec4 fragColor;

            void main(void) {
                float r = abs(sin(vTextureCoord.x * 10.0 + uTime));
                float g = abs(cos(vTextureCoord.y * 10.0 + uTime));
                float b = abs(sin((vTextureCoord.x + vTextureCoord.y) * 5.0));
                fragColor = vec4(r, g, b, 1.0);
            }
            "#,
        )?;

        let program = Self::link_program_gl2(&gl, &vert_shader, &frag_shader)?;
        gl.use_program(Some(&program));

        // Create vertex buffer
        let vertices: [f32; 8] = [
            -1.0, -1.0,
             1.0, -1.0,
            -1.0,  1.0,
             1.0,  1.0,
        ];

        let vertex_buffer = gl.create_buffer().ok_or("Failed to create buffer")?;
        gl.bind_buffer(WebGl2RenderingContext::ARRAY_BUFFER, Some(&vertex_buffer));

        unsafe {
            let vert_array = js_sys::Float32Array::view(&vertices);
            gl.buffer_data_with_array_buffer_view(
                WebGl2RenderingContext::ARRAY_BUFFER,
                &vert_array,
                WebGl2RenderingContext::STATIC_DRAW,
            );
        }

        let position_attr = gl.get_attrib_location(&program, "aVertexPosition") as u32;
        gl.vertex_attrib_pointer_with_i32(
            position_attr, 2, WebGl2RenderingContext::FLOAT, false, 0, 0
        );
        gl.enable_vertex_attrib_array(position_attr);

        // Clear and draw
        gl.clear_color(0.0, 0.0, 0.0, 1.0);
        gl.clear(WebGl2RenderingContext::COLOR_BUFFER_BIT);
        gl.draw_arrays(WebGl2RenderingContext::TRIANGLE_STRIP, 0, 4);

        // Read pixels
        let mut pixels = vec![0u8; 4 * 16 * 16];
        gl.read_pixels_with_opt_u8_array(
            120, 120, 16, 16,
            WebGl2RenderingContext::RGBA,
            WebGl2RenderingContext::UNSIGNED_BYTE,
            Some(&mut pixels),
        )?;

        let pixel_hash = pixels.iter()
            .take(64)
            .map(|p| format!("{:02x}", p))
            .collect::<String>();

        Ok(pixel_hash)
    }
}