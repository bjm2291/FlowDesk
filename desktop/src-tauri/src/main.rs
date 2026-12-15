#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod model;
mod reminders;
mod storage;

use tauri::Manager;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let data_dir = app.path().app_local_data_dir()?;
            app.manage(storage::DesktopStorage::new(data_dir)?);
            app.manage(model::DesktopModel::new()?);
            reminders::start_clock(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            storage::desktop_get_link,
            storage::desktop_set_link,
            storage::desktop_default_folder,
            storage::desktop_pick_folder,
            storage::desktop_read_workspace,
            storage::desktop_write_workspace,
            storage::desktop_signature,
            storage::desktop_export_file,
            model::desktop_model_chat,
            model::desktop_cancel_model,
            reminders::desktop_schedule_notice,
        ])
        .run(tauri::generate_context!())
        .expect("FlowDesk desktop failed to start");
}
