mod commands;
mod database;
mod settings;

use commands::{
    delete_note, explain_with_ai, get_image_info, get_settings, list_notes, open_resource,
    process_image, save_note, save_settings, set_api_key,
};

pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_settings,
            save_settings,
            set_api_key,
            explain_with_ai,
            open_resource,
            list_notes,
            save_note,
            delete_note,
            get_image_info,
            process_image
        ])
        .run(tauri::generate_context!())
        .expect("MegaSparx failed to start");
}
