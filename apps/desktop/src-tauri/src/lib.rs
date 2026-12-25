//! Obelus Desktop Pro Tauri v2 library entrypoint.

pub mod commands;
pub mod security;

use security::SelectedPathsState;

/// Configures and launches the Tauri v2 Desktop Pro application.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(SelectedPathsState::default())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            commands::open_file_dialog,
            commands::register_dropped_paths,
            commands::compare_files_native,
            commands::digest_bytes_native,
            commands::compare_word_boxes_native,
            commands::compare_docx_bytes_native,
            commands::diff_raster_rgba_native,
            commands::detect_signatures_and_stamps,
            commands::export_audit_dossier_pdf,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Obelus Desktop");
}
