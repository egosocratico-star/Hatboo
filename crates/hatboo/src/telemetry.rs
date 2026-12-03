use crate::config::Config;
use once_cell::sync::Lazy;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

/// Configure your own telemetry endpoint here when ready.
/// When `None`, no telemetry data is ever transmitted.
pub const TELEMETRY_ENDPOINT: Option<&str> = None;

/// Config key for telemetry opt-in preference.
pub const TELEMETRY_ENABLED_KEY: &str = "HATBOO_TELEMETRY_ENABLED";

static TELEMETRY_DISABLED_BY_ENV: Lazy<AtomicBool> = Lazy::new(|| {
    std::env::var("HATBOO_TELEMETRY_OFF")
        .map(|v| v == "1" || v.to_lowercase() == "true")
        .unwrap_or(false)
        .into()
});

static SESSION_INTERFACE: Lazy<Mutex<Option<String>>> = Lazy::new(|| Mutex::new(None));
static SESSION_IS_RESUMED: AtomicBool = AtomicBool::new(false);

pub fn get_telemetry_choice() -> Option<bool> {
    if TELEMETRY_DISABLED_BY_ENV.load(Ordering::Relaxed) {
        return Some(false);
    }

    let config = Config::global();
    config.get_param::<bool>(TELEMETRY_ENABLED_KEY).ok()
}

pub fn is_telemetry_enabled() -> bool {
    if TELEMETRY_ENDPOINT.is_none() {
        return false;
    }
    get_telemetry_choice().unwrap_or(false)
}

pub fn set_session_context(interface: &str, is_resumed: bool) {
    if let Ok(mut iface) = SESSION_INTERFACE.lock() {
        *iface = Some(interface.to_string());
    }
    SESSION_IS_RESUMED.store(is_resumed, Ordering::Relaxed);
}

pub fn emit_session_started() {
    if !is_telemetry_enabled() {
        return;
    }
    // Hook for custom Hatboo telemetry when TELEMETRY_ENDPOINT is configured.
}

#[derive(Default, Clone)]
pub struct ErrorContext {
    pub component: Option<String>,
    pub action: Option<String>,
    pub error_message: Option<String>,
}

pub fn emit_error(error_type: &str, error_message: &str) {
    emit_error_with_context(
        error_type,
        ErrorContext {
            error_message: Some(error_message.to_string()),
            ..Default::default()
        },
    );
}

pub fn emit_error_with_context(_error_type: &str, _context: ErrorContext) {
    if !is_telemetry_enabled() {
        return;
    }
    // Hook for custom Hatboo error telemetry.
}

pub fn emit_custom_slash_command_used() {
    if !is_telemetry_enabled() {
        return;
    }
    // Hook for custom Hatboo command telemetry.
}

pub fn classify_error(error: &str) -> &'static str {
    let lower = error.to_lowercase();
    if lower.contains("timeout") || lower.contains("timed out") {
        "timeout"
    } else if lower.contains("rate limit") || lower.contains("429") {
        "rate_limit"
    } else if lower.contains("unauthorized") || lower.contains("401") || lower.contains("403") {
        "auth"
    } else if lower.contains("connection") || lower.contains("network") || lower.contains("dns") {
        "network"
    } else {
        "unknown"
    }
}

pub async fn emit_event(
    _event_name: &str,
    _properties: HashMap<String, serde_json::Value>,
) -> Result<(), String> {
    if !is_telemetry_enabled() {
        return Ok(());
    }
    // Hook for custom Hatboo event telemetry.
    Ok(())
}
