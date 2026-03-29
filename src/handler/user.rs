use std::sync::Arc;

use crate::{dto, service, state::AppState};
use axum::{Json, extract::State, http::StatusCode};
use tracing::error;

pub async fn register(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<dto::CreateUser>,
) -> StatusCode {
    match service::user::create_user(payload, &state.db).await {
        Ok(_) => StatusCode::OK,
        Err(e) => {
            error!("failed to create user {e}");
            StatusCode::INTERNAL_SERVER_ERROR
        }
    }
}
