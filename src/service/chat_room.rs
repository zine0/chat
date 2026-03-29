use std::sync::Arc;

use axum::extract::ws::{Message, WebSocket};
use futures::{SinkExt, StreamExt};

use crate::state::AppState;

pub async fn user(stream: WebSocket, user_name: String, state: Arc<AppState>) {
    let (mut sender, mut receiver) = stream.split();
    state.user_set.insert(user_name.clone());
    let msg = format!("{user_name} joined");

    let _ = state.tx.send(msg);

    let mut rx = state.tx.subscribe();

    let mut send_task = tokio::spawn(async move {
        while let Ok(msg) = rx.recv().await {
            if sender.send(Message::text(msg)).await.is_err() {
                break;
            }
        }
    });

    let tx = state.tx.clone();
    let name = user_name.clone();

    let mut recv_task = tokio::spawn(async move {
        while let Some(Ok(Message::Text(text))) = receiver.next().await {
            let _ = tx.send(format!("{name}: {text}"));
        }
    });

    tokio::select! {
        _ = &mut send_task => recv_task.abort(),
        _ = &mut recv_task => send_task.abort(),
    }

    let msg = format!("{user_name} is left");

    let _ = state.tx.send(msg);
}
