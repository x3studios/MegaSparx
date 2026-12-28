use crate::{database, settings::{self, Settings}};
use image::{imageops::FilterType, GenericImageView};
use serde::Serialize;
use serde_json::{json, Value};
use tauri::AppHandle;
use url::Url;

#[tauri::command]
pub fn get_settings(app: AppHandle) -> Result<Settings, String> {
    settings::load(&app)
}

#[tauri::command]
pub fn save_settings(app: AppHandle, settings: Settings) -> Result<Settings, String> {
    settings::save(&app, settings)
}

#[tauri::command]
pub fn set_api_key(value: String) -> Result<(), String> {
    settings::set_api_key(&value)
}

#[tauri::command]
pub async fn explain_with_ai(app: AppHandle, text: String, student_work: String) -> Result<String, String> {
    let source = text.trim();
    if source.is_empty() { return Err("Enter a topic or question first.".into()); }
    if source.len() > 8_000 || student_work.len() > 4_000 {
        return Err("Keep the question under 8,000 characters and your working under 4,000 characters.".into());
    }
    let cfg = settings::load(&app)?;
    let api_key = settings::read_api_key()?;
    let endpoint = settings::validate_endpoint(&cfg.ai_endpoint)?;
    let url = format!("{endpoint}/chat/completions");
    let work = if student_work.trim().is_empty() { "No working provided yet." } else { student_work.trim() };
    let request = json!({
        "model": cfg.ai_model,
        "temperature": 0.25,
        "messages": [
            {"role":"system","content":"You are a patient study tutor for a school student. Help them understand the material rather than doing assessed work for them. Do not provide a ready-to-submit final answer. First explain the key concept in plain language, then give a short sequence of reasoning steps and one useful hint or next step. If the prompt is an exercise, ask the learner to attempt the next step themselves. Correct misconceptions clearly. Keep the explanation age-appropriate."},
            {"role":"user","content":format!("Study material or question:\n{source}\n\nMy working so far:\n{work}\n\nHelp me learn how to approach this.")}
        ]
    });
    let client = reqwest::Client::builder().timeout(std::time::Duration::from_secs(75)).build().map_err(|e| e.to_string())?;
    let response = client.post(url).bearer_auth(api_key).json(&request).send().await
        .map_err(|e| format!("AI request failed: {e}"))?;
    let status = response.status();
    let body: Value = response.json().await.map_err(|e| format!("Could not read the AI response: {e}"))?;
    if !status.is_success() {
        let message = body.pointer("/error/message").and_then(Value::as_str).unwrap_or("The AI provider rejected the request.");
        return Err(format!("AI provider error ({}): {}", status.as_u16(), message.chars().take(500).collect::<String>()));
    }
    let content = body.pointer("/choices/0/message/content").and_then(Value::as_str)
        .ok_or_else(|| "The AI provider returned an unexpected response format.".to_string())?.trim().to_owned();
    if content.is_empty() { return Err("The AI provider returned an empty explanation.".into()); }
    let _ = database::record_study_topic(&app, "Study Coach session");
    Ok(content)
}

#[tauri::command]
pub fn open_resource(url: String) -> Result<(), String> {
    let parsed = Url::parse(url.trim()).map_err(|_| "Enter a valid website URL.".to_string())?;
    if !matches!(parsed.scheme(), "https" | "http") || parsed.host_str().is_none() || !parsed.username().is_empty() || parsed.password().is_some() {
        return Err("Only normal HTTP or HTTPS website links can be opened.".into());
    }
    open::that(parsed.as_str()).map_err(|e| format!("Could not open your browser: {e}"))
}

#[tauri::command]
pub fn list_notes(app: AppHandle) -> Result<Vec<database::Note>, String> {
    database::list_notes(&app)
}

#[tauri::command]
pub fn save_note(app: AppHandle, id: Option<String>, title: String, content: String) -> Result<database::Note, String> {
    database::save_note(&app, id, &title, &content)
}

#[tauri::command]
pub fn delete_note(app: AppHandle, id: String) -> Result<(), String> {
    database::delete_note(&app, &id)
}

#[derive(Serialize)]
pub struct ImageInfo {
    width: u32,
    height: u32,
    format: String,
}

#[tauri::command]
pub fn get_image_info(path: String) -> Result<ImageInfo, String> {
    let image = image::open(&path).map_err(|e| format!("Could not read image: {e}"))?;
    let (width, height) = image.dimensions();
    let format = image::ImageFormat::from_path(&path).map(|f| format!("{f:?}")).unwrap_or_else(|_| "unknown".into());
    Ok(ImageInfo { width, height, format })
}

#[tauri::command]
pub fn process_image(path: String, max_dimension: u32) -> Result<String, String> {
    if !(256..=4096).contains(&max_dimension) { return Err("Maximum image dimension must be between 256 and 4096 pixels.".into()); }
    let input = std::path::PathBuf::from(&path);
    let image = image::open(&input).map_err(|e| format!("Could not open image: {e}"))?;
    let (width, height) = image.dimensions();
    if width <= max_dimension && height <= max_dimension { return Err("This image is already within the selected dimensions.".into()); }
    let resized = image.resize(max_dimension, max_dimension, FilterType::Lanczos3);
    let output = input.with_file_name(format!("{}-optimized.png", input.file_stem().and_then(|s| s.to_str()).unwrap_or("image")));
    resized.save(&output).map_err(|e| format!("Could not save optimized image: {e}"))?;
    Ok(output.to_string_lossy().to_string())
}
