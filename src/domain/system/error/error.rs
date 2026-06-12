use axum::{
    http::status::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;

#[derive(Debug)]
pub struct SystemError {
    pub status_code: StatusCode,
    pub message: String,
}

impl SystemError {
    pub fn new(status_code: StatusCode, message: impl Into<String>) -> Self {
        Self {
            status_code,
            message: message.into(),
        }
    }
    pub fn new_internal_server_error() -> Self {
        Self {
            status_code: StatusCode::INTERNAL_SERVER_ERROR,
            message: String::from("Internal Server Error"),
        }
    }
}

#[derive(Serialize)]
struct ErrorBody {
    error: String,
}

impl IntoResponse for SystemError {
    fn into_response(self) -> Response {
        (
            self.status_code,
            Json(ErrorBody {
                error: self.message,
            }),
        )
            .into_response()
    }
}
