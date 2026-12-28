use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};
use tauri::{AppHandle, Manager};
use url::Url;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theme: String,
    pub ai_endpoint: String,
    pub ai_model: String,
    pub api_key_configured: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: "dark".into(),
            ai_endpoint: "https://api.openai.com/v1".into(),
            ai_model: "gpt-4o-mini".into(),
            api_key_configured: false,
        }
    }
}

pub fn settings_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_data_dir().map_err(|e| format!("Could not resolve application data folder: {e}"))?;
    fs::create_dir_all(&dir).map_err(|e| format!("Could not create application data folder: {e}"))?;
    Ok(dir.join("settings.json"))
}

pub fn load(app: &AppHandle) -> Result<Settings, String> {
    let path = settings_path(app)?;
    let mut settings = match fs::read_to_string(path) {
        Ok(content) => serde_json::from_str::<Settings>(&content).unwrap_or_default(),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Settings::default(),
        Err(error) => return Err(format!("Could not read settings: {error}")),
    };
    settings.api_key_configured = read_api_key().is_ok();
    Ok(settings)
}

pub fn save(app: &AppHandle, mut settings: Settings) -> Result<Settings, String> {
    settings.theme = match settings.theme.as_str() {
        "light" => "light".into(),
        _ => "dark".into(),
    };
    settings.ai_endpoint = validate_endpoint(&settings.ai_endpoint)?;
    let model = settings.ai_model.trim();
    if model.is_empty() || model.len() > 160 {
        return Err("Enter a valid model name (1–160 characters).".into());
    }
    settings.ai_model = model.to_owned();
    settings.api_key_configured = read_api_key().is_ok();
    let path = settings_path(app)?;
    let content = serde_json::to_string_pretty(&settings).map_err(|e| e.to_string())?;
    let temp = path.with_extension("json.tmp");
    fs::write(&temp, content).map_err(|e| format!("Could not write settings: {e}"))?;
    fs::rename(&temp, &path).map_err(|e| format!("Could not replace settings file: {e}"))?;
    Ok(settings)
}

pub fn validate_endpoint(endpoint: &str) -> Result<String, String> {
    let value = endpoint.trim().trim_end_matches('/');
    let parsed = Url::parse(value).map_err(|_| "The AI endpoint must be a valid HTTPS URL.".to_string())?;
    if parsed.scheme() != "https" {
        return Err("The AI endpoint must use HTTPS.".into());
    }
    if parsed.host_str().is_none() || !parsed.username().is_empty() || parsed.password().is_some() {
        return Err("The AI endpoint URL is not valid.".into());
    }
    Ok(value.to_owned())
}

pub fn set_api_key(value: &str) -> Result<(), String> {
    let key = value.trim();
    if key.len() < 8 || key.len() > 4096 {
        return Err("The API key looks invalid. Check it and try again.".into());
    }
    let entry = keyring::Entry::new("MegaSparx", "study-ai-api-key")
        .map_err(|e| format!("Could not access the Windows credential store: {e}"))?;
    entry.set_password(key).map_err(|e| format!("Could not save the API key securely: {e}"))
}

pub fn read_api_key() -> Result<String, String> {
    let entry = keyring::Entry::new("MegaSparx", "study-ai-api-key")
        .map_err(|e| format!("Could not access the Windows credential store: {e}"))?;
    entry.get_password().map_err(|_| "No AI API key is configured. Add one in Settings.".into())
}
