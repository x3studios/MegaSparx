use chrono::Utc;
use rusqlite::{params, Connection};
use serde::Serialize;
use tauri::{AppHandle, Manager};
use uuid::Uuid;

#[derive(Debug, Serialize)]
pub struct Note {
    pub id: String,
    pub title: String,
    pub content: String,
    pub created_at: String,
    pub updated_at: String,
}

fn connection(app: &AppHandle) -> Result<Connection, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let conn = Connection::open(dir.join("study.sqlite3")).map_err(|e| format!("Could not open local database: {e}"))?;
    conn.execute_batch(
        "PRAGMA journal_mode=WAL;
         PRAGMA foreign_keys=ON;
         CREATE TABLE IF NOT EXISTS notes (
            id TEXT PRIMARY KEY NOT NULL,
            title TEXT NOT NULL,
            content TEXT NOT NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
         );
         CREATE TABLE IF NOT EXISTS study_history (
            id TEXT PRIMARY KEY NOT NULL,
            topic TEXT NOT NULL,
            created_at TEXT NOT NULL
         );",
    ).map_err(|e| format!("Could not initialise local database: {e}"))?;
    Ok(conn)
}

pub fn list_notes(app: &AppHandle) -> Result<Vec<Note>, String> {
    let conn = connection(app)?;
    let mut stmt = conn.prepare("SELECT id, title, content, created_at, updated_at FROM notes ORDER BY updated_at DESC LIMIT 200")
        .map_err(|e| e.to_string())?;
    let rows = stmt.query_map([], |row| Ok(Note {
        id: row.get(0)?, title: row.get(1)?, content: row.get(2)?,
        created_at: row.get(3)?, updated_at: row.get(4)?,
    })).map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

pub fn save_note(app: &AppHandle, id: Option<String>, title: &str, content: &str) -> Result<Note, String> {
    let title = title.trim();
    let content = content.trim();
    if title.is_empty() || title.len() > 180 { return Err("A note title is required (maximum 180 characters).".into()); }
    if content.is_empty() || content.len() > 100_000 { return Err("Note content must be between 1 and 100,000 characters.".into()); }
    let conn = connection(app)?;
    let now = Utc::now().to_rfc3339();
    let note_id = id.filter(|value| !value.trim().is_empty()).unwrap_or_else(|| Uuid::new_v4().to_string());
    let existing: Option<String> = conn.query_row("SELECT created_at FROM notes WHERE id = ?1", [&note_id], |row| row.get(0)).ok();
    let created_at = existing.unwrap_or_else(|| now.clone());
    conn.execute(
        "INSERT INTO notes (id, title, content, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(id) DO UPDATE SET title=excluded.title, content=excluded.content, updated_at=excluded.updated_at",
        params![note_id, title, content, created_at, now],
    ).map_err(|e| format!("Could not save note: {e}"))?;
    Ok(Note { id: note_id, title: title.into(), content: content.into(), created_at, updated_at: now })
}

pub fn delete_note(app: &AppHandle, id: &str) -> Result<(), String> {
    let conn = connection(app)?;
    conn.execute("DELETE FROM notes WHERE id = ?1", [id]).map_err(|e| format!("Could not delete note: {e}"))?;
    Ok(())
}

pub fn record_study_topic(app: &AppHandle, topic: &str) -> Result<(), String> {
    let conn = connection(app)?;
    conn.execute("INSERT INTO study_history (id, topic, created_at) VALUES (?1, ?2, ?3)",
        params![Uuid::new_v4().to_string(), topic.chars().take(180).collect::<String>(), Utc::now().to_rfc3339()])
        .map_err(|e| format!("Could not record study activity: {e}"))?;
    Ok(())
}
