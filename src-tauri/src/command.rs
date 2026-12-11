use crate::spotifyapi::spotifyapi_auth_config::load_config;
use crate::spotifyapi::spotifyapi_auth_url::{
    base64encode, build_auth_url, generate_random_string, sha256,
};

#[tauri::command]
pub fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
pub fn get_auth_link() -> Result<String, String> {
    let config = load_config().map_err(|e| e.to_string())?;

    let code_verifier = generate_random_string(64);
    let code_challenge = base64encode(&sha256(code_verifier.clone()));

    return Ok(build_auth_url(
        &config.client_id,
        &config.redirect_uri,
        &config.scope,
        &code_challenge,
    ));
}
