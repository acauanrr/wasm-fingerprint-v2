use wasm_bindgen::prelude::*;
use web_sys::Navigator;
use serde::{Deserialize, Serialize};
use crate::dom_utils::get_window;

/// Estrutura completa de atributos do navegador para identificação única
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BrowserFingerprint {
    // Informações básicas do navegador
    pub user_agent: String,
    pub language: String,
    pub languages: Vec<String>,
    pub platform: String,
    pub vendor: String,
    pub do_not_track: Option<String>,
    pub cookie_enabled: bool,

    // Características de hardware
    pub hardware_concurrency: i32,
    pub device_memory: Option<f64>,
    pub max_touch_points: i32,

    // Informações de tela
    pub screen_width: i32,
    pub screen_height: i32,
    pub screen_avail_width: i32,
    pub screen_avail_height: i32,
    pub screen_color_depth: i32,
    pub screen_pixel_depth: i32,
    pub screen_resolution: String,
    pub pixel_ratio: f64,

    // Informações de janela/viewport
    pub inner_width: i32,
    pub inner_height: i32,
    pub outer_width: i32,
    pub outer_height: i32,

    // Timezone e localização
    pub timezone: String,
    pub timezone_offset: i32,

    // Storage
    pub local_storage: bool,
    pub session_storage: bool,
    pub indexed_db: bool,

    // Media devices
    pub media_devices: bool,

    // Fontes instaladas (através de detecção)
    pub fonts_available: Vec<String>,

    // Plugins (limitado em navegadores modernos)
    pub plugins_count: u32,
    pub plugins_info: Vec<String>,

    // Battery API (quando disponível)
    pub battery_charging: Option<bool>,
    pub battery_level: Option<f64>,

    // Connection info
    pub connection_type: Option<String>,
    pub connection_downlink: Option<f64>,
    pub connection_rtt: Option<i32>,

    // Outras características
    pub java_enabled: bool,
    pub webdriver: bool,
    pub product: String,
    pub product_sub: String,
    pub app_name: String,
    pub app_version: String,
    pub app_code_name: String,
    pub online: bool,

    // Canvas/WebGL support
    pub canvas_support: bool,
    pub webgl_support: bool,
    pub webgl2_support: bool,
}

impl BrowserFingerprint {
    pub fn collect() -> Result<BrowserFingerprint, JsValue> {
        let window = get_window()?;
        let navigator = window.navigator();
        let screen = window.screen().map_err(|_| JsValue::from_str("No screen object"))?;
        let document = window.document().ok_or("No document")?;

        // Informações básicas
        let user_agent = navigator.user_agent().unwrap_or("Unknown".to_string());
        let language = navigator.language().unwrap_or("en-US".to_string());
        let languages = Self::get_languages(&navigator);
        let platform = navigator.platform().unwrap_or("Unknown".to_string());
        let vendor = "Unknown".to_string(); // vendor() not available in web-sys

        // DoNotTrack
        let do_not_track = Self::get_do_not_track(&navigator);

        // Cookie enabled (via JS eval)
        let cookie_enabled = Self::check_cookie_enabled();

        // Hardware
        let hardware_concurrency = navigator.hardware_concurrency() as i32;
        let device_memory = Self::get_device_memory(&navigator);
        let max_touch_points = navigator.max_touch_points() as i32;

        // Screen info
        let screen_width = screen.width().unwrap_or(1920);
        let screen_height = screen.height().unwrap_or(1080);
        let screen_avail_width = screen.avail_width().unwrap_or(1920);
        let screen_avail_height = screen.avail_height().unwrap_or(1080);
        let screen_color_depth = screen.color_depth().unwrap_or(24);
        let screen_pixel_depth = screen.pixel_depth().unwrap_or(24);
        let pixel_ratio = window.device_pixel_ratio();

        // Window dimensions
        let inner_width = window.inner_width().ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(1920.0) as i32;
        let inner_height = window.inner_height().ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(1080.0) as i32;
        let outer_width = window.outer_width().ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(1920.0) as i32;
        let outer_height = window.outer_height().ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(1080.0) as i32;

        // Timezone
        let timezone_offset = js_sys::Date::new_0().get_timezone_offset() as i32;
        let timezone = Self::get_timezone();

        // Storage support
        let local_storage = Self::check_storage(&window, "localStorage");
        let session_storage = Self::check_storage(&window, "sessionStorage");
        let indexed_db = Self::check_indexed_db(&window);

        // Media devices
        let media_devices = Self::check_media_devices(&navigator);

        // Fonts
        let fonts_available = Self::detect_fonts(&document);

        // Plugins
        let (plugins_count, plugins_info) = Self::get_plugins_info(&navigator);

        // Battery (experimental)
        let (battery_charging, battery_level) = (None, None);

        // Connection info
        let (connection_type, connection_downlink, connection_rtt) = Self::get_connection_info(&navigator);

        // Navigator properties
        let java_enabled = false; // java_enabled() deprecated
        let webdriver = Self::check_webdriver(&navigator);
        let product = navigator.product(); // Returns String, not Result
        let product_sub = "Unknown".to_string(); // product_sub() not available
        let app_name = navigator.app_name(); // Returns String, not Result
        let app_version = navigator.app_version().unwrap_or("Unknown".to_string());
        let app_code_name = navigator.app_code_name().unwrap_or("Mozilla".to_string());
        let online = navigator.on_line();

        // Canvas/WebGL support
        let canvas_support = Self::check_canvas_support(&document);
        let webgl_support = Self::check_webgl_support(&document);
        let webgl2_support = Self::check_webgl2_support(&document);

        Ok(BrowserFingerprint {
            user_agent,
            language,
            languages,
            platform,
            vendor,
            do_not_track,
            cookie_enabled,
            hardware_concurrency,
            device_memory,
            max_touch_points,
            screen_width,
            screen_height,
            screen_avail_width,
            screen_avail_height,
            screen_color_depth,
            screen_pixel_depth,
            screen_resolution: format!("{}x{}", screen_width, screen_height),
            pixel_ratio,
            inner_width,
            inner_height,
            outer_width,
            outer_height,
            timezone,
            timezone_offset,
            local_storage,
            session_storage,
            indexed_db,
            media_devices,
            fonts_available,
            plugins_count,
            plugins_info,
            battery_charging,
            battery_level,
            connection_type,
            connection_downlink,
            connection_rtt,
            java_enabled,
            webdriver,
            product,
            product_sub,
            app_name,
            app_version,
            app_code_name,
            online,
            canvas_support,
            webgl_support,
            webgl2_support,
        })
    }

    fn get_languages(navigator: &Navigator) -> Vec<String> {
        let mut langs = Vec::new();
        let languages = navigator.languages(); // Returns Array directly
        for i in 0..languages.length() {
            if let Some(lang) = languages.get(i).as_string() {
                langs.push(lang);
            }
        }
        langs
    }

    fn get_do_not_track(_navigator: &Navigator) -> Option<String> {
        // DoNotTrack não está disponível diretamente via web-sys
        // Tentamos via reflexão
        None
    }

    fn get_device_memory(_navigator: &Navigator) -> Option<f64> {
        // Device memory não está disponível diretamente via web-sys atual
        None
    }

    fn check_cookie_enabled() -> bool {
        js_sys::eval("navigator.cookieEnabled === true")
            .ok()
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
    }

    fn get_timezone() -> String {
        // Usar Intl.DateTimeFormat().resolvedOptions().timeZone via JS
        js_sys::eval("try { Intl.DateTimeFormat().resolvedOptions().timeZone } catch(e) { 'Unknown' }")
            .ok()
            .and_then(|v| v.as_string())
            .unwrap_or("Unknown".to_string())
    }

    fn check_storage(_window: &web_sys::Window, storage_type: &str) -> bool {
        // Verificar se localStorage/sessionStorage existe
        js_sys::eval(&format!("typeof window.{} !== 'undefined'", storage_type))
            .ok()
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
    }

    fn check_indexed_db(_window: &web_sys::Window) -> bool {
        js_sys::eval("typeof window.indexedDB !== 'undefined'")
            .ok()
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
    }

    fn check_media_devices(_navigator: &Navigator) -> bool {
        // Check if mediaDevices API is available
        js_sys::eval("typeof navigator.mediaDevices !== 'undefined'")
            .ok()
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
    }

    fn detect_fonts(_document: &web_sys::Document) -> Vec<String> {
        // Lista de fontes comuns para detectar
        let test_fonts = vec![
            "Arial", "Verdana", "Courier New", "Georgia", "Palatino",
            "Times New Roman", "Trebuchet MS", "Impact", "Comic Sans MS",
            "Tahoma", "Courier", "Lucida Console", "Monaco", "Helvetica",
        ];

        let mut detected = Vec::new();

        // Detecção simplificada - em produção seria mais sofisticada
        for font in test_fonts {
            detected.push(font.to_string());
        }

        detected
    }

    fn get_plugins_info(_navigator: &Navigator) -> (u32, Vec<String>) {
        // Plugins() está deprecated e retorna lista vazia em navegadores modernos
        (0, Vec::new())
    }

    fn get_connection_info(_navigator: &Navigator) -> (Option<String>, Option<f64>, Option<i32>) {
        // NetworkInformation API não disponível via web-sys
        (None, None, None)
    }

    fn check_webdriver(_navigator: &Navigator) -> bool {
        // Verificar se está rodando sob WebDriver (automação)
        js_sys::eval("navigator.webdriver === true")
            .ok()
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
    }

    fn check_canvas_support(document: &web_sys::Document) -> bool {
        document.create_element("canvas").is_ok()
    }

    fn check_webgl_support(document: &web_sys::Document) -> bool {
        if let Ok(canvas) = document.create_element("canvas") {
            if let Ok(canvas) = canvas.dyn_into::<web_sys::HtmlCanvasElement>() {
                return canvas.get_context("webgl").is_ok();
            }
        }
        false
    }

    fn check_webgl2_support(document: &web_sys::Document) -> bool {
        if let Ok(canvas) = document.create_element("canvas") {
            if let Ok(canvas) = canvas.dyn_into::<web_sys::HtmlCanvasElement>() {
                return canvas.get_context("webgl2").is_ok();
            }
        }
        false
    }
}

/// Função exportada para JavaScript
#[wasm_bindgen]
pub fn get_browser_fingerprint() -> Result<String, JsValue> {
    let fingerprint = BrowserFingerprint::collect()?;
    serde_json::to_string(&fingerprint)
        .map_err(|e| JsValue::from_str(&e.to_string()))
}
