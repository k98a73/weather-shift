use axum::Json;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use utoipa::ToSchema;

use crate::application::check_health::Unavailable;

/// API が返すエラー。状態と `code` の対応は docs/api/specification.md に従う。
pub enum ApiError {
    NotFound,
    MethodNotAllowed,
    Unavailable,
}

/// RFC 9457 の problem details に `code` を加えた応答本文。
#[derive(Serialize, ToSchema)]
pub struct Problem {
    #[schema(example = "about:blank")]
    r#type: &'static str,
    title: &'static str,
    status: u16,
    code: &'static str,
    detail: &'static str,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, title, code, detail) = match self {
            Self::NotFound => (
                StatusCode::NOT_FOUND,
                "Not Found",
                "not_found",
                "対象が見つかりません。",
            ),
            Self::MethodNotAllowed => (
                StatusCode::METHOD_NOT_ALLOWED,
                "Method Not Allowed",
                "method_not_allowed",
                "このメソッドは使えません。",
            ),
            Self::Unavailable => (
                StatusCode::SERVICE_UNAVAILABLE,
                "Service Unavailable",
                "unavailable",
                "データベースに接続できません。",
            ),
        };
        let problem = Problem {
            r#type: "about:blank",
            title,
            status: status.as_u16(),
            code,
            detail,
        };
        (
            status,
            [(header::CONTENT_TYPE, "application/problem+json")],
            Json(problem),
        )
            .into_response()
    }
}

impl From<Unavailable> for ApiError {
    fn from(_: Unavailable) -> Self {
        Self::Unavailable
    }
}
