// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
mod command;
pub mod spotifyapi;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            command::greet,
            command::get_auth_link
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
