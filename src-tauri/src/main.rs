// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod spotifyapi;

use std::sync::LazyLock;

use spotifyapi::spotifyapi_auth_config::{load_config, SpotifyConfig};
use spotifyapi::spotifyapi_auth_server::{create_app, OAuthState};
use spotifyapi::spotifyapi_auth_url::{
    base64encode, build_auth_url, generate_random_string, sha256,
};
use spotifyapi::spotifyapi_client::ApiClient;

static CONFIG: LazyLock<SpotifyConfig> =
    LazyLock::new(|| load_config().expect("Fehler beim Laden der SpotifyConfig"));
static CODE_VERIFIER: LazyLock<String> = LazyLock::new(|| generate_random_string(64));
fn main() {
    spotify_miniplayer_lib::run()
}

async fn generate_auth_url() -> Result<String, Box<dyn std::error::Error>> {
    let code_challenge = base64encode(&sha256(CODE_VERIFIER.clone()));
    let auth_url = build_auth_url(
        &CONFIG.client_id,
        &CONFIG.redirect_uri,
        &CONFIG.scope,
        &code_challenge,
    );

    Ok(auth_url)
}

async fn wait_for_user_authentication() -> Result<String, Box<dyn std::error::Error>> {
    let client = ApiClient::new(CONFIG.client_id.clone(), CONFIG.client_secret.clone());

    let (sender, receiver) = tokio::sync::oneshot::channel::<String>();
    let state = OAuthState::new(sender);

    let app = create_app(state);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080").await?;

    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });

    let code = receiver.await?;
    let access_token = client
        .get_access_token(&code, &CONFIG.redirect_uri, &CODE_VERIFIER)
        .await?;

    Ok(access_token)
}
