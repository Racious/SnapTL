mod commands;

use commands::auth::{clear_api_key, load_api_key, load_glossary, save_api_key, save_glossary};
use commands::gemini::call_gemini_ocr_translate;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::default().build())
        .invoke_handler(tauri::generate_handler![
            save_api_key,
            load_api_key,
            clear_api_key,
            save_glossary,
            load_glossary,
            call_gemini_ocr_translate,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
