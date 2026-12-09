use std::env;

pub struct SpotifyConfig {
    pub client_id: String,
    pub client_secret: String,
    pub redirect_uri: String,
    pub scope: String,
}

pub fn load_config() -> Result<SpotifyConfig, Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    let client_id = env::var("API_CLIENT_ID")?;
    let client_secret = env::var("API_CLIENT_SECRET")?;

    Ok(SpotifyConfig {
        client_id,
        client_secret,
        redirect_uri: "http://127.0.0.1:8080/callback".to_string(),
        scope: "user-read-email user-read-private user-read-currently-playing".to_string(),
    })
    // let scope = "streaming user-read-playback-state user-modify-playback-state user-read-currently-playing playlist-read-private playlist-modify-private user-read-email";
}
