mod api;
mod app;
mod auth;
mod config;
mod services;

use app::{AppState, create_app};
use auth::{base64encode, build_auth_url, generate_random_string, sha256};
use config::load_config;
use services::api_client::ApiClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = load_config()?;
    let client = ApiClient::new(config.client_id.clone(), config.client_secret.clone());

    let (sender, receiver) = tokio::sync::oneshot::channel::<String>();
    let state = AppState::new(sender);

    let code_verifier = generate_random_string(64);
    let code_challenge = base64encode(&sha256(code_verifier.clone()));
    let auth_url = build_auth_url(
        &config.client_id,
        &config.redirect_uri,
        &config.scope,
        &code_challenge,
    );

    println!("{}", auth_url);

    let app = create_app(state);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080").await?;

    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });

    let code = receiver.await?;
    let access_token = client
        .get_access_token(&code, &config.redirect_uri, &code_verifier)
        .await?;

    //requests after authorization

    let user_response = client.get_current_user(&access_token).await?;
    let track_response = client.get_current_playing_track(&access_token).await?;

    println!("Spotify account ID: {}", user_response.id);
    println!(
        "Spotify display name: {}",
        user_response.display_name.as_deref().unwrap_or("Not available")
    );

    if let Some(track) = track_response.item {
        println!("Aktueller Song: {}", track.name);
    }

    Ok(())
}
