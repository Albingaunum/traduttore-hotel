use crate::bot::{GameSimulator, HandHistory};
use axum::{
    extract::State,
    http::StatusCode,
    response::Json,
    routing::get,
    Router,
};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::sync::Arc;
use tower_http::services::ServeDir;
use tower_http::cors::{CorsLayer, Any};

#[derive(Clone)]
pub struct AppState {
    pub game: Arc<RwLock<Option<GameSimulator>>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct StatsResponse {
    pub total_hands: usize,
    pub player1_name: String,
    pub player2_name: String,
    pub player1_stack: f32,
    pub player2_stack: f32,
    pub player1_wins: usize,
    pub player2_wins: usize,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct HandsResponse {
    pub hands: Vec<HandHistory>,
}

pub struct WebServer {
    state: AppState,
}

impl WebServer {
    pub fn new() -> Self {
        WebServer {
            state: AppState {
                game: Arc::new(RwLock::new(None)),
            },
        }
    }

    pub fn set_game(&mut self, game: GameSimulator) {
        *self.state.game.write() = Some(game);
    }

    pub async fn start(self, port: u16) {
        let addr = SocketAddr::from(([127, 0, 0, 1], port));

        let cors = CorsLayer::new()
            .allow_origin(Any)
            .allow_methods(Any)
            .allow_headers(Any);

        let app = Router::new()
            .route("/api/stats", get(get_stats))
            .route("/api/hands", get(get_hands))
            .route("/api/recent_hands", get(get_recent_hands))
            .route("/health", get(health_check))
            .with_state(self.state)
            .layer(cors)
            .nest_service("/", ServeDir::new("www"));

        println!("[WEB] Dashboard running at http://{}", addr);
        println!("[WEB] Open in browser to see live statistics");

        let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
        axum::serve(listener, app).await.unwrap();
    }
}

impl Default for WebServer {
    fn default() -> Self {
        Self::new()
    }
}

async fn health_check() -> &'static str {
    "OK"
}

async fn get_stats(State(state): State<AppState>) -> Result<Json<StatsResponse>, StatusCode> {
    let game_lock = state.game.read();

    if let Some(game) = game_lock.as_ref() {
        let history = game.get_hand_history();
        let p1 = game.player1.read();
        let p2 = game.player2.read();

        let p1_wins = history
            .iter()
            .filter(|h| h.winner == p1.name)
            .count();
        let p2_wins = history
            .iter()
            .filter(|h| h.winner == p2.name)
            .count();

        Ok(Json(StatsResponse {
            total_hands: history.len(),
            player1_name: p1.name.clone(),
            player2_name: p2.name.clone(),
            player1_stack: p1.stack,
            player2_stack: p2.stack,
            player1_wins: p1_wins,
            player2_wins: p2_wins,
        }))
    } else {
        Err(StatusCode::SERVICE_UNAVAILABLE)
    }
}

async fn get_hands(State(state): State<AppState>) -> Result<Json<HandsResponse>, StatusCode> {
    let game_lock = state.game.read();

    if let Some(game) = game_lock.as_ref() {
        let hands = game.get_hand_history();
        Ok(Json(HandsResponse { hands }))
    } else {
        Err(StatusCode::SERVICE_UNAVAILABLE)
    }
}

async fn get_recent_hands(
    State(state): State<AppState>,
) -> Result<Json<HandsResponse>, StatusCode> {
    let game_lock = state.game.read();

    if let Some(game) = game_lock.as_ref() {
        let hands = game.get_recent_hands(20);
        Ok(Json(HandsResponse { hands }))
    } else {
        Err(StatusCode::SERVICE_UNAVAILABLE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_web_server_creation() {
        let server = WebServer::new();
        assert!(server.state.game.read().is_none());
    }
}
