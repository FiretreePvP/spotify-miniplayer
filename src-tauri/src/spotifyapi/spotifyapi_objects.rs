use serde::Deserialize;

#[derive(Deserialize)]
pub struct TokenResponse {
    pub access_token: String,
}

#[derive(Deserialize)]
pub struct ArtistResponse {
    pub name: String,
}

#[derive(Deserialize)]
pub struct PlaybackResponse {
    pub item: Option<TrackObjectResponse>,
}

#[derive(Deserialize)]
pub struct TrackObjectResponse {
    pub name: String,
}

#[derive(Deserialize)]
pub struct CurrentUser {
    pub id: String,
    pub display_name: Option<String>,
}

#[derive(Deserialize)]
pub struct CurrentTrack {
    pub name: String,
}

#[derive(Deserialize)]
pub struct CurrentlyPlaying {
    pub item: Option<CurrentTrack>,
}
