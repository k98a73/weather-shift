use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::application::login::{Login, TOKEN_LIFETIME_SECONDS};
use crate::application::register::Register;
use crate::domain::user::{Email, Name, Password, Role};
use crate::presentation::error::{ApiError, Problem};

// Serde は構造体を配列からも復元するため、flatten でトップレベルをオブジェクトに限定する。
#[derive(Deserialize)]
pub struct Object<T> {
    #[serde(flatten)]
    fields: T,
}

#[derive(Deserialize, ToSchema)]
pub struct RegisterRequest {
    /// 前後の空白を除いて1〜100文字
    #[schema(min_length = 1, max_length = 100, example = "山田太郎")]
    name: String,
    /// 大文字は小文字に揃える
    #[schema(format = "email", max_length = 254, example = "taro@example.com")]
    email: String,
    /// 文字種の組み合わせは求めない
    #[schema(format = Password, min_length = 15, max_length = 128, example = "correct horse battery staple")]
    password: String,
    role: Role,
}

#[derive(Serialize, ToSchema)]
pub struct UserResponse {
    id: Uuid,
    name: String,
    email: String,
    role: Role,
}

#[derive(Deserialize, ToSchema)]
pub struct LoginRequest {
    /// 大文字は小文字に揃える
    #[schema(format = "email", max_length = 254, example = "taro@example.com")]
    email: String,
    #[schema(format = Password, min_length = 15, max_length = 128, example = "correct horse battery staple")]
    password: String,
}

#[derive(Serialize, ToSchema)]
pub struct LoginResponse {
    /// HS256 の JWT。`sub`（利用者 ID）、`role`、`exp` を持つ
    access_token: String,
    #[schema(example = "Bearer")]
    token_type: &'static str,
    /// 有効期間（秒）
    #[schema(example = 3600)]
    expires_in: u64,
}

/// 利用者を登録する
#[utoipa::path(
    post,
    path = "/api/v1/auth/register",
    request_body = RegisterRequest,
    responses(
        (status = 201, description = "登録した利用者", body = UserResponse),
        (status = 400, description = "形式や値が不正（`invalid_request`）", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "公開デモでは登録不可（`demo_restricted`）", body = Problem, content_type = "application/problem+json"),
        (status = 409, description = "登録済みのメール（`email_taken`）", body = Problem, content_type = "application/problem+json"),
        (status = 503, description = "DB に接続できない（`unavailable`）", body = Problem, content_type = "application/problem+json"),
    )
)]
pub async fn register(
    State(register): State<Register>,
    body: Result<Json<Object<RegisterRequest>>, JsonRejection>,
) -> Result<(StatusCode, Json<UserResponse>), ApiError> {
    let Json(Object { fields: body }) = body?;
    let user = register
        .run(
            Name::parse(&body.name)?,
            Email::parse(&body.email)?,
            Password::parse(body.password)?,
            body.role,
        )
        .await?;
    let response = UserResponse {
        id: user.id.0,
        name: user.name.as_str().to_owned(),
        email: user.email.as_str().to_owned(),
        role: user.role,
    };
    Ok((StatusCode::CREATED, Json(response)))
}

/// ログインしてアクセストークンを受け取る
#[utoipa::path(
    post,
    path = "/api/v1/auth/login",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "1時間有効なアクセストークン", body = LoginResponse),
        (status = 400, description = "形式や値が不正（`invalid_request`）", body = Problem, content_type = "application/problem+json"),
        (status = 401, description = "メールかパスワードが違う（`invalid_credentials`）", body = Problem, content_type = "application/problem+json"),
        (status = 503, description = "DB に接続できない（`unavailable`）", body = Problem, content_type = "application/problem+json"),
    )
)]
pub async fn login(
    State(login): State<Login>,
    body: Result<Json<Object<LoginRequest>>, JsonRejection>,
) -> Result<Json<LoginResponse>, ApiError> {
    let Json(Object { fields: body }) = body?;
    let access_token = login
        .run(&Email::parse(&body.email)?, Password::parse(body.password)?)
        .await?;
    Ok(Json(LoginResponse {
        access_token,
        token_type: "Bearer",
        expires_in: TOKEN_LIFETIME_SECONDS,
    }))
}
