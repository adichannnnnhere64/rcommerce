use axum::{
    extract::{Request, State},
    middleware::Next,
    response::IntoResponse,
};

use crate::domain::system::error::error::SystemError;

// ErrorContext contains all the state required to succefully handle request errors.
#[derive(Clone)]
pub struct ErrorContext;

pub async fn error(
    State(_context): State<ErrorContext>,
    request: Request,
    next: Next,
) -> Result<impl IntoResponse, SystemError> {
    let response = next.run(request).await;
    Ok(response)
}
