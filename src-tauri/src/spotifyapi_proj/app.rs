use std::{collections::HashMap, sync::Arc};

use axum::{
    Router,
    extract::{Query, State},
    response::Html,
    routing::get,
};
use tokio::sync::oneshot;

#[derive(Clone)]
pub struct AppState {
    sender: Arc<tokio::sync::Mutex<Option<oneshot::Sender<String>>>>,
}

impl AppState {
    pub fn new(sender: oneshot::Sender<String>) -> Self {
        Self {
            sender: Arc::new(tokio::sync::Mutex::new(Some(sender))),
        }
    }
}

pub fn create_app(state: AppState) -> Router {
    Router::new()
        .route("/callback", get(callback))
        .with_state(state)
}

pub async fn callback(
    State(state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> Html<String> {
    if let Some(code) = params.get("code") {
        if let Some(sender) = state.sender.lock().await.take() {
            let _ = sender.send(code.clone());
        }

        Html(
            "<h1>Spotify Authorization erfolgreich!</h1>\
             <p>Du kannst dieses Fenster schließen.</p>"
                .to_string(),
        )
    } else {
        let error = params.get("error").map(String::as_str).unwrap_or("unknown");
        Html(format!("Spotify Authorization fehlgeschlagen: {}", error))
    }
}
