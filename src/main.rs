use std::sync::Arc;

use axum::{
    Router,
    routing::{get, post},
};
use dashmap::DashSet;
use sea_orm::{ConnectionTrait, Database, Schema};
use tokio::{net::TcpListener, sync::broadcast};

use crate::state::AppState;
mod dto;
mod handler;
mod models;
mod service;
mod state;
mod utils;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().init();
    let user_set = DashSet::new();
    let (tx, _) = broadcast::channel::<String>(32);

    let db = Database::connect("postgres://myuser:mypassword@localhost/chat").await?;

    let builder = db.get_database_backend();
    let schema = Schema::new(builder);
    let stmt = builder.build(&schema.create_table_from_entity(models::user::Entity));
    db.execute_raw(stmt).await?;

    let app_state = Arc::new(AppState { user_set, tx, db });

    let app = Router::new()
        .route("/ws", get(handler::ws))
        .route("/user", post(handler::register))
        .with_state(app_state);

    let lister = TcpListener::bind("127.0.0.1:3000").await?;

    axum::serve(lister, app).await?;
    Ok(())
}
