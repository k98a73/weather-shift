use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use utoipa::ToSchema;

use crate::application::check_health::DatabaseUnavailable;
use crate::application::events::EventError;
use crate::application::login::LoginError;
use crate::application::register::RegisterError;
use crate::domain::user::InvalidValue;

pub enum ApiError {
    InvalidRequest(&'static str),
    Unauthorized,
    InvalidCredentials,
    Forbidden,
    DemoRestricted,
    NotFound,
    MethodNotAllowed,
    EmailTaken,
    SlotCancelled,
    InvalidState(&'static str),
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
        let requires_bearer_challenge = matches!(self, Self::Unauthorized);
        let (status, title, code, detail) = match self {
            Self::InvalidRequest(detail) => (
                StatusCode::BAD_REQUEST,
                "Bad Request",
                "invalid_request",
                detail,
            ),
            Self::Unauthorized => (
                StatusCode::UNAUTHORIZED,
                "Unauthorized",
                "unauthorized",
                "ログインが必要です。",
            ),
            Self::InvalidCredentials => (
                StatusCode::UNAUTHORIZED,
                "Unauthorized",
                "invalid_credentials",
                "メールアドレスかパスワードが違います。",
            ),
            Self::Forbidden => (
                StatusCode::FORBIDDEN,
                "Forbidden",
                "forbidden",
                "この操作をする権限がありません。",
            ),
            Self::DemoRestricted => (
                StatusCode::FORBIDDEN,
                "Forbidden",
                "demo_restricted",
                "公開デモでは新規登録できません。",
            ),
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
            Self::EmailTaken => (
                StatusCode::CONFLICT,
                "Conflict",
                "email_taken",
                "このメールアドレスは登録済みです。",
            ),
            Self::SlotCancelled => (
                StatusCode::CONFLICT,
                "Conflict",
                "slot_cancelled",
                "中止した開催枠は削除できません。",
            ),
            Self::InvalidState(detail) => {
                (StatusCode::CONFLICT, "Conflict", "invalid_state", detail)
            }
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
        let mut response = (
            status,
            [(header::CONTENT_TYPE, "application/problem+json")],
            Json(problem),
        )
            .into_response();
        if requires_bearer_challenge {
            response
                .headers_mut()
                .insert(header::WWW_AUTHENTICATE, HeaderValue::from_static("Bearer"));
        }
        response
    }
}

impl From<DatabaseUnavailable> for ApiError {
    fn from(_: DatabaseUnavailable) -> Self {
        Self::Unavailable
    }
}

impl From<JsonRejection> for ApiError {
    fn from(_: JsonRejection) -> Self {
        Self::InvalidRequest("本文を JSON として読み取れないか、項目に過不足があります。")
    }
}

impl From<PathRejection> for ApiError {
    fn from(_: PathRejection) -> Self {
        Self::InvalidRequest("ID の形式が正しくありません。")
    }
}

impl From<QueryRejection> for ApiError {
    fn from(_: QueryRejection) -> Self {
        Self::InvalidRequest("クエリパラメーターの形式が正しくありません。")
    }
}

impl From<InvalidValue> for ApiError {
    fn from(InvalidValue(detail): InvalidValue) -> Self {
        Self::InvalidRequest(detail)
    }
}

impl From<RegisterError> for ApiError {
    fn from(error: RegisterError) -> Self {
        match error {
            RegisterError::EmailTaken => Self::EmailTaken,
            RegisterError::Database(error) => error.into(),
        }
    }
}

impl From<EventError> for ApiError {
    fn from(error: EventError) -> Self {
        match error {
            EventError::NotFound => Self::NotFound,
            EventError::NotOwner => Self::Forbidden,
            EventError::SlotCancelled => Self::SlotCancelled,
            EventError::SlotEnded => Self::InvalidState("終了した開催枠の日時は変更できません。"),
            EventError::InvalidValue(error) => error.into(),
            EventError::Database(error) => error.into(),
        }
    }
}

impl From<LoginError> for ApiError {
    fn from(error: LoginError) -> Self {
        match error {
            LoginError::InvalidCredentials => Self::InvalidCredentials,
            LoginError::Database(error) => error.into(),
        }
    }
}
