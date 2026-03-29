use std::{collections::HashMap, sync::Arc};

use axum::{
    extract::{Query, State, WebSocketUpgrade},
    response::IntoResponse,
};

use crate::state::AppState;

use crate::service::chat_room;

pub async fn ws(
    ws: WebSocketUpgrade,
    Query(querys): Query<HashMap<String, String>>,
    State(state): State<Arc<AppState>>,
) -> impl IntoResponse {
    let user_name = querys.get("user_name").unwrap().to_owned();
    ws.on_upgrade(|socket| chat_room::user(socket, user_name, state))
}
