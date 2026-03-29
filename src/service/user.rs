use sea_orm::{ActiveValue::Set, DatabaseConnection, EntityTrait};

use crate::{dto::CreateUser, models, utils::hash_password};

pub async fn create_user(payload: CreateUser, db: &DatabaseConnection) -> anyhow::Result<()> {
    let user_name = payload.user_name;
    let password = payload.password;

    let password = hash_password(password)?;

    let user = models::user::ActiveModel {
        user_name: Set(user_name),
        password: Set(password),
        ..Default::default()
    };
    models::user::Entity::insert(user).exec(db).await?;
    Ok(())
}
