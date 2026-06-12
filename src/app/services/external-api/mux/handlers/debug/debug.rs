use axum::{extract::State, response::IntoResponse, Json};
use commerce_starter_kit::{
    domain::system::error::error::SystemError,
    lib::database::database,
};
use sqlx::PgPool;
use std::sync::Arc;

#[derive(Clone)]
pub struct DebugContext {
    pub db: PgPool,
}

pub async fn check_database_status(
    State(context): State<Arc<DebugContext>>,
) -> Result<impl IntoResponse, SystemError> {
    if let Err(err) = database::readiness_check(&context.db, 10).await {
        return Err(SystemError::new(
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            err.to_string(),
        ));
    };

    Ok(Json("database OK"))
}
