use std::result;

use axum::http::response;

use crate::api::spotify::*;

pub struct ApiClient {
    client: reqwest::Client,
    id: String,
    secret: String,
}

impl ApiClient {
    pub fn new(id: String, secret: String) -> Self {
        Self {
            client: reqwest::Client::new(),
            id,
            secret,
        }
    }

    pub async fn get_access_token(
        &self,
        code: &str,
        redirect_uri: &str,
        code_verifier: &str,
    ) -> Result<String, reqwest::Error> {
        let response = self
            .client
            .post("https://accounts.spotify.com/api/token")
            .form(&[
                ("grant_type", "authorization_code"),
                ("code", code),
                ("redirect_uri", redirect_uri),
                ("client_id", &self.id),
                ("code_verifier", code_verifier),
            ])
            .send()
            .await?;

        let token_respone: TokenResponse = response.json().await?;

        Ok(token_respone.access_token)
    }

    pub async fn get_artist(&self, access_token: String) -> Result<String, reqwest::Error> {
        let response = self
            .client
            .get("https://api.spotify.com/v1/artists/4Z8W4fKeB5YxbusRsdQVPb")
            .bearer_auth(&access_token)
            .send()
            .await?;

        let artist_respone: ArtistResponse = response.json().await?;

        Ok(artist_respone.name)
    }

    pub async fn get_playback_song(
        &self,
        access_token: String,
    ) -> Result<Option<TrackObjectResponse>, reqwest::Error> {
        let response = self
            .client
            .get("https://api.spotify.com/v1/me/player")
            .bearer_auth(&access_token)
            .send()
            .await?;

        let song_response: PlaybackResponse = response.json().await?;

        Ok(song_response.item)
    }

    pub async fn get_current_user(
        &self,
        access_token: &str,
    ) -> Result<CurrentUser, reqwest::Error> {
        let response = self
            .client
            .get("https://api.spotify.com/v1/me")
            .bearer_auth(&access_token)
            .send()
            .await?;

        let user_response: CurrentUser = response.json().await?;

        Ok(user_response)
    }

    pub async fn get_current_playing_track(
        &self,
        access_token: &str
    ) -> Result<CurrentlyPlaying, reqwest::Error> {
        let response = self
            .client
            .get("https://api.spotify.com/v1/me/player/currently-playing")
            .bearer_auth(access_token)
            .send()
            .await?;

        let track_response: CurrentlyPlaying = response.json().await?;

        Ok(track_response)
    }
}
