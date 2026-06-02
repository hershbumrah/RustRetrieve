use axum::{Json, http::StatusCode,};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct EchoReq {
    message: String,
}

#[derive(Serialize)]
pub struct EchoResp {
    respo: String,
}

#[derive(Serialize)]
pub struct ErrorResponse {
    error: String,
}

pub async fn echo_msg(Json(payload): Json<EchoReq>) -> Result<Json<EchoResp>, (StatusCode, Json<ErrorResponse>)> {
    if payload.message.trim().is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                error: "message cannot be empty".to_string(),
            }),
        ));
    }

    Ok(Json(EchoResp {
        respo: payload.message,
    }))
}

