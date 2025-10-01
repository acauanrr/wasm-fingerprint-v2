use wasm_bindgen::prelude::*;
use web_sys::window;
use serde::{Deserialize, Serialize};
use sha2::{Sha256, Digest};

mod canvas_fingerprint;
mod webgl_fingerprint;
mod audio_fingerprint;
mod browser_fingerprint;
mod utils;
mod dom_utils;

use crate::canvas_fingerprint::CanvasFingerprint;
use crate::webgl_fingerprint::WebGLFingerprint;
use crate::audio_fingerprint::AudioFingerprint;
use crate::browser_fingerprint::BrowserFingerprint;
use crate::dom_utils::get_window;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
}

macro_rules! console_log {
    ($($t:tt)*) => (log(&format_args!($($t)*).to_string()))
}

/// Estrutura principal de dados do fingerprint
#[derive(Serialize, Deserialize, Debug)]
pub struct FingerprintData {
    pub fingerprint_hash: String,
    pub canvas_fingerprint: CanvasFingerprintData,
    pub webgl_fingerprint: WebGLFingerprintData,
    pub audio_fingerprint: AudioFingerprintData,
    pub browser_fingerprint: BrowserFingerprint,
    pub timestamp: f64,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct CanvasFingerprintData {
    pub hash: String,
    pub data_url: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct WebGLFingerprintData {
    pub hash: String,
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

#[derive(Serialize, Deserialize, Debug)]
pub struct AudioFingerprintData {
    pub hash: String,
    pub sample_rate: i32,
    pub fingerprint_value: f32,
}

/// Coletor principal de fingerprint
#[wasm_bindgen]
pub struct FingerprintCollector {
    data: Option<FingerprintData>,
}

#[wasm_bindgen]
impl FingerprintCollector {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Result<FingerprintCollector, JsValue> {
        utils::set_panic_hook();
        console_log!("FingerprintCollector initialized");

        Ok(FingerprintCollector {
            data: None,
        })
    }

    /// Coleta o fingerprint completo (Proposta A)
    #[wasm_bindgen]
    pub async fn collect_fingerprint(&mut self) -> Result<String, JsValue> {
        console_log!("Starting fingerprint collection (Proposta A)...");

        // 1. Canvas Fingerprint
        console_log!("Collecting Canvas fingerprint...");
        let canvas_fp = CanvasFingerprint::collect()?;
        let canvas_hash = self.hash_data(&canvas_fp);

        let canvas_data = CanvasFingerprintData {
            hash: canvas_hash,
            data_url: canvas_fp,
        };

        // 2. WebGL Fingerprint
        console_log!("Collecting WebGL fingerprint...");
        let webgl_info = WebGLFingerprint::collect()?;

        // Create hash from the full fingerprint info
        let webgl_composite = format!(
            "{}|{}|{}|{}|{}x{}|{}|{}",
            webgl_info.version,
            webgl_info.vendor,
            webgl_info.renderer,
            webgl_info.extensions.join(","),
            webgl_info.max_viewport_width,
            webgl_info.max_viewport_height,
            webgl_info.shading_language_version,
            webgl_info.render_hash
        );
        let webgl_hash = self.hash_data(&webgl_composite);

        let webgl_data = WebGLFingerprintData {
            hash: webgl_hash,
            version: webgl_info.version,
            vendor: webgl_info.vendor,
            renderer: webgl_info.renderer,
            extensions: webgl_info.extensions,
            max_texture_size: webgl_info.max_texture_size,
            max_viewport_width: webgl_info.max_viewport_width,
            max_viewport_height: webgl_info.max_viewport_height,
            vertex_precision: webgl_info.vertex_precision,
            fragment_precision: webgl_info.fragment_precision,
            shading_language_version: webgl_info.shading_language_version,
            render_hash: webgl_info.render_hash,
        };

        // 3. Audio Fingerprint
        console_log!("Collecting Audio fingerprint...");
        let audio_fp = AudioFingerprint::collect().await?;
        let audio_hash = self.hash_data(&audio_fp);

        // Parse audio value (sum of samples)
        let audio_value: f32 = audio_fp.parse().unwrap_or(0.0);

        let audio_data = AudioFingerprintData {
            hash: audio_hash,
            sample_rate: 44100,
            fingerprint_value: audio_value,
        };

        // 4. Browser Fingerprint (Enhanced)
        console_log!("Collecting Browser fingerprint...");
        let browser_fp = BrowserFingerprint::collect()?;

        // 5. Generate composite hash
        let composite = format!(
            "canvas:{}|webgl:{}|audio:{}|browser:{:?}",
            canvas_data.hash,
            webgl_data.hash,
            audio_data.hash,
            browser_fp
        );
        let fingerprint_hash = self.hash_data(&composite);

        // Build final data structure
        let fingerprint_data = FingerprintData {
            fingerprint_hash: fingerprint_hash.clone(),
            canvas_fingerprint: canvas_data,
            webgl_fingerprint: webgl_data,
            audio_fingerprint: audio_data,
            browser_fingerprint: browser_fp,
            timestamp: js_sys::Date::now(),
        };

        self.data = Some(fingerprint_data);

        // Serialize to JSON
        let json = serde_json::to_string(self.data.as_ref().unwrap())
            .map_err(|e| JsValue::from_str(&format!("Serialization error: {}", e)))?;

        console_log!("Fingerprint collection complete!");
        console_log!("Final hash: {}", fingerprint_hash);

        Ok(json)
    }

    /// Retorna o hash composto do fingerprint
    #[wasm_bindgen]
    pub fn get_fingerprint_hash(&self) -> Result<String, JsValue> {
        self.data.as_ref()
            .map(|d| d.fingerprint_hash.clone())
            .ok_or_else(|| JsValue::from_str("Fingerprint not collected yet"))
    }

    /// Gera hash SHA-256 de uma string
    fn hash_data(&self, data: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(data.as_bytes());
        format!("{:x}", hasher.finalize())
    }

    /// Envia fingerprint para o servidor
    #[wasm_bindgen]
    pub async fn send_to_server(&self, endpoint: &str) -> Result<String, JsValue> {
        let window = window().ok_or("No window object")?;

        let data = self.data.as_ref()
            .ok_or_else(|| JsValue::from_str("No fingerprint data to send"))?;

        let json = serde_json::to_string(data)
            .map_err(|e| JsValue::from_str(&format!("Serialization error: {}", e)))?;

        let opts = web_sys::RequestInit::new();
        opts.set_method("POST");
        opts.set_body(&JsValue::from_str(&json));

        let headers = web_sys::Headers::new()?;
        headers.set("Content-Type", "application/json")?;
        opts.set_headers(&headers);

        let request = web_sys::Request::new_with_str_and_init(endpoint, &opts)?;

        let resp_value = wasm_bindgen_futures::JsFuture::from(
            window.fetch_with_request(&request)
        ).await?;

        let resp: web_sys::Response = resp_value.dyn_into()?;

        if resp.ok() {
            console_log!("Fingerprint sent successfully to {}", endpoint);

            // Parse response
            let json_promise = resp.json()?;
            let json_value = wasm_bindgen_futures::JsFuture::from(json_promise).await?;
            let response_text = js_sys::JSON::stringify(&json_value)?
                .as_string()
                .unwrap_or("{}".to_string());

            Ok(response_text)
        } else {
            Err(JsValue::from_str(&format!("Server error: {}", resp.status())))
        }
    }
}

// Funções auxiliares exportadas para JavaScript

/// Log de detalhes da janela
#[wasm_bindgen]
pub fn log_window_details() {
    if let Ok(window) = get_window() {
        let width = window.inner_width().unwrap_or(JsValue::from(-1));
        let height = window.inner_height().unwrap_or(JsValue::from(-1));

        web_sys::console::log_1(&format!("Window width: {:?}", width).into());
        web_sys::console::log_1(&format!("Window height: {:?}", height).into());

        if let Ok(navigator) = window.navigator().user_agent() {
            web_sys::console::log_1(&format!("User Agent: {}", navigator).into());
        }
    }
}

// Exportar funções individuais de coleta
pub use crate::canvas_fingerprint::get_canvas_fingerprint;
pub use crate::webgl_fingerprint::get_webgl_fingerprint;
pub use crate::audio_fingerprint::{get_audio_fingerprint, get_audio_fingerprint_hash};
pub use crate::browser_fingerprint::get_browser_fingerprint;
