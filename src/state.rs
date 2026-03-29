use dashmap::DashSet;
use sea_orm::DatabaseConnection;
use tokio::sync::broadcast;

pub struct AppState {
    pub user_set: DashSet<String>,
    pub tx: broadcast::Sender<String>,
    pub db: DatabaseConnection,
}
