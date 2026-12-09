use std::result;

use axum::http::response;

use super::spotifyapi_objects::*;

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
        access_token: &str,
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
