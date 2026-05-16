use tauri::AppHandle;
use tauri_plugin_store::StoreExt;

const STORE_PATH: &str = "config.json";

#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct GlossaryEntry {
    pub id: String,
    pub source: String,
    pub target: String,
}

#[tauri::command]
pub async fn save_api_key(app: AppHandle, api_key: String) -> Result<(), String> {
    let store = app.store(STORE_PATH).map_err(|e| e.to_string())?;
    store.set("gemini_api_key", serde_json::Value::String(api_key));
    store.save().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn load_api_key(app: AppHandle) -> Result<Option<String>, String> {
    let store = app.store(STORE_PATH).map_err(|e| e.to_string())?;
    Ok(store.get("gemini_api_key").and_then(|v| v.as_str().map(str::to_string)))
}

#[tauri::command]
pub async fn clear_api_key(app: AppHandle) -> Result<(), String> {
    let store = app.store(STORE_PATH).map_err(|e| e.to_string())?;
    store.delete("gemini_api_key");
    store.save().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn save_glossary(app: AppHandle, entries: Vec<GlossaryEntry>) -> Result<(), String> {
    let store = app.store(STORE_PATH).map_err(|e| e.to_string())?;
    let json = serde_json::to_value(&entries).map_err(|e| e.to_string())?;
    store.set("glossary", json);
    store.save().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn load_glossary(app: AppHandle) -> Result<Option<Vec<GlossaryEntry>>, String> {
    let store = app.store(STORE_PATH).map_err(|e| e.to_string())?;
    match store.get("glossary") {
        Some(v) => serde_json::from_value(v).map(Some).map_err(|e| e.to_string()),
        None => Ok(None),
    }
}
