//! 認証が必要なハンドラーの引数にする。引数の型が、必要なロールを表す。

use std::future::ready;

use axum::extract::{FromRef, FromRequestParts};
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;

use crate::application::authenticate::{Authenticate, AuthenticatedUser};
use crate::domain::user::{Role, UserId};
use crate::presentation::error::ApiError;

pub struct Organizer(pub UserId);

pub struct Participant(pub UserId);

impl<S> FromRequestParts<S> for AuthenticatedUser
where
    Authenticate: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = ApiError;

    fn from_request_parts(
        parts: &mut Parts,
        state: &S,
    ) -> impl Future<Output = Result<Self, ApiError>> {
        let user = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.split_once(' '))
            .filter(|(scheme, _)| scheme.eq_ignore_ascii_case("Bearer"))
            .and_then(|(_, token)| Authenticate::from_ref(state).run(token));
        ready(user.ok_or(ApiError::Unauthorized))
    }
}

impl<S> FromRequestParts<S> for Organizer
where
    Authenticate: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, ApiError> {
        let user = AuthenticatedUser::from_request_parts(parts, state).await?;
        match user.role {
            Role::Organizer => Ok(Self(user.id)),
            Role::Participant => Err(ApiError::Forbidden),
        }
    }
}

impl<S> FromRequestParts<S> for Participant
where
    Authenticate: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, ApiError> {
        let user = AuthenticatedUser::from_request_parts(parts, state).await?;
        match user.role {
            Role::Participant => Ok(Self(user.id)),
            Role::Organizer => Err(ApiError::Forbidden),
        }
    }
}
