use sea_orm::{Database, DatabaseConnection, DbErr};

use crate::config::AppConfig;

pub type DbPool = DatabaseConnection;

pub async fn connect_db(
    app_config: &AppConfig
) -> Result<DbPool, DbErr> {
    let db_url = &app_config.db_url;

    Database::connect(db_url).await
}