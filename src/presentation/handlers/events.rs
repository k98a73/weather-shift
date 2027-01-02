use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use utoipa::openapi::schema::{ObjectBuilder, Type};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::application::events::Events;
use crate::domain::event::{
    Change, Description, Event, EventChanges, EventDetails, EventId, Latitude, LocationName,
    Longitude, MaxPrecipitationProbability, MaxWindSpeed,
};
use crate::domain::user::{InvalidValue, Name};
use crate::presentation::authentication::Organizer;
use crate::presentation::error::{ApiError, Problem};
use crate::presentation::handlers::{Object, check_limit, default_limit};

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ListEventsQuery {
    /// 1ページの件数
    #[serde(default = "default_limit")]
    #[param(minimum = 1, maximum = 100, default = 20)]
    limit: u8,
    /// 前のページの `next_cursor`。省略すると先頭から返す
    cursor: Option<Uuid>,
}

#[derive(Serialize, ToSchema)]
pub struct EventResponse {
    id: Uuid,
    organizer_id: Uuid,
    name: String,
    description: String,
    latitude: f64,
    longitude: f64,
    #[schema(required)]
    location_name: Option<String>,
    #[schema(required)]
    max_precipitation_probability: Option<u8>,
    #[schema(required)]
    max_wind_speed_mps: Option<f64>,
}

impl From<Event> for EventResponse {
    fn from(event: Event) -> Self {
        let details = event.details;
        Self {
            id: event.id.0,
            organizer_id: event.organizer_id.0,
            name: details.name.as_str().to_owned(),
            description: details.description.as_str().to_owned(),
            latitude: details.latitude.degrees(),
            longitude: details.longitude.degrees(),
            location_name: details.location_name.map(|name| name.as_str().to_owned()),
            max_precipitation_probability: details
                .max_precipitation_probability
                .map(MaxPrecipitationProbability::percent),
            max_wind_speed_mps: details
                .max_wind_speed_mps
                .map(MaxWindSpeed::meters_per_second),
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct EventListResponse {
    items: Vec<EventResponse>,
    /// 次のページの `cursor`。最後のページでは `null`
    #[schema(required)]
    next_cursor: Option<Uuid>,
}

fn event_name_schema() -> ObjectBuilder {
    // ECMAScript の \s と str::trim の空白は異なるため、Unicode White_Space を明示する。
    let space = r"\u0009-\u000D\u0020\u0085\u00A0\u1680\u2000-\u200A\u2028\u2029\u202F\u205F\u3000";
    ObjectBuilder::new()
        .schema_type(Type::String)
        .description(Some("前後の空白を除いて1〜100文字。NUL は使用不可"))
        .min_length(Some(1))
        .pattern(Some(format!(
            r"^[{space}]*[^{space}\u0000][^\u0000]{{0,99}}[{space}]*$"
        )))
        .examples(["週末キャンプ"])
}

#[derive(Deserialize, ToSchema)]
pub struct CreateEventRequest {
    #[schema(schema_with = event_name_schema)]
    name: String,
    #[serde(default)]
    #[schema(
        default = "",
        max_length = 2000,
        pattern = r"^[^\u0000]*$",
        example = "焚き火を囲む1泊2日"
    )]
    description: String,
    #[schema(minimum = -90, maximum = 90, example = 35.3606)]
    latitude: f64,
    #[schema(minimum = -180, maximum = 180, example = 138.7274)]
    longitude: f64,
    #[schema(max_length = 200, pattern = r"^[^\u0000]*$", example = "ふもとの広場")]
    location_name: Option<String>,
    /// 開催する降水確率の上限（%）
    #[schema(minimum = 0, maximum = 100, example = 50)]
    max_precipitation_probability: Option<i64>,
    /// 開催する風速の上限（m/s）
    #[schema(exclusive_minimum = 0, maximum = 100, example = 10.0)]
    max_wind_speed_mps: Option<f64>,
}

impl TryFrom<CreateEventRequest> for EventDetails {
    type Error = InvalidValue;

    fn try_from(request: CreateEventRequest) -> Result<Self, InvalidValue> {
        Ok(Self {
            name: Name::parse(&request.name)?,
            description: Description::parse(request.description)?,
            latitude: Latitude::parse(request.latitude)?,
            longitude: Longitude::parse(request.longitude)?,
            location_name: request.location_name.map(LocationName::parse).transpose()?,
            max_precipitation_probability: request
                .max_precipitation_probability
                .map(MaxPrecipitationProbability::parse)
                .transpose()?,
            max_wind_speed_mps: request
                .max_wind_speed_mps
                .map(MaxWindSpeed::parse)
                .transpose()?,
        })
    }
}

/// 省略した項目は変更しない。`location_name`、`max_precipitation_probability`、
/// `max_wind_speed_mps` は `null` で値を消せる。ほかの項目の `null` は400
#[derive(Deserialize, ToSchema)]
pub struct UpdateEventRequest {
    #[serde(default)]
    #[schema(schema_with = event_name_schema)]
    name: Change<String>,
    #[serde(default)]
    #[schema(value_type = String, max_length = 2000, pattern = r"^[^\u0000]*$", example = "焚き火を囲む1泊2日")]
    description: Change<String>,
    #[serde(default)]
    #[schema(value_type = f64, minimum = -90, maximum = 90, example = 35.3606)]
    latitude: Change<f64>,
    #[serde(default)]
    #[schema(value_type = f64, minimum = -180, maximum = 180, example = 138.7274)]
    longitude: Change<f64>,
    /// `null` で値を消す
    #[serde(default)]
    #[schema(value_type = Option<String>, max_length = 200, pattern = r"^[^\u0000]*$", example = "ふもとの広場")]
    location_name: Change<Option<String>>,
    /// 開催する降水確率の上限（%）。`null` で値を消す
    #[serde(default)]
    #[schema(value_type = Option<i64>, minimum = 0, maximum = 100, example = 50)]
    max_precipitation_probability: Change<Option<i64>>,
    /// 開催する風速の上限（m/s）。`null` で値を消す
    #[serde(default)]
    #[schema(value_type = Option<f64>, exclusive_minimum = 0, maximum = 100, example = 10.0)]
    max_wind_speed_mps: Change<Option<f64>>,
}

impl TryFrom<UpdateEventRequest> for EventChanges {
    type Error = InvalidValue;

    fn try_from(request: UpdateEventRequest) -> Result<Self, InvalidValue> {
        Ok(Self {
            name: request.name.try_map(|name| Name::parse(&name))?,
            description: request.description.try_map(Description::parse)?,
            latitude: request.latitude.try_map(Latitude::parse)?,
            longitude: request.longitude.try_map(Longitude::parse)?,
            location_name: request
                .location_name
                .try_map(|name| name.map(LocationName::parse).transpose())?,
            max_precipitation_probability: request
                .max_precipitation_probability
                .try_map(|percent| percent.map(MaxPrecipitationProbability::parse).transpose())?,
            max_wind_speed_mps: request
                .max_wind_speed_mps
                .try_map(|speed| speed.map(MaxWindSpeed::parse).transpose())?,
        })
    }
}

/// イベントを ID の順に一覧する
#[utoipa::path(
    get,
    path = "/api/v1/events",
    params(ListEventsQuery),
    responses(
        (status = 200, description = "イベントの1ページ", body = EventListResponse),
        (status = 400, description = "形式や値が不正（`invalid_request`）", body = Problem, content_type = "application/problem+json"),
        (status = 503, description = "DB に接続できない（`unavailable`）", body = Problem, content_type = "application/problem+json"),
    )
)]
pub async fn list_events(
    State(events): State<Events>,
    query: Result<Query<ListEventsQuery>, QueryRejection>,
) -> Result<Json<EventListResponse>, ApiError> {
    let Query(ListEventsQuery { limit, cursor }) = query?;
    let page = events
        .list(cursor.map(EventId), check_limit(limit)?)
        .await?;
    Ok(Json(EventListResponse {
        items: page.items.into_iter().map(EventResponse::from).collect(),
        next_cursor: page.next_cursor.map(|id| id.0),
    }))
}

/// イベントを作成する
#[utoipa::path(
    post,
    path = "/api/v1/events",
    request_body = CreateEventRequest,
    responses(
        (status = 201, description = "作成したイベント", body = EventResponse),
        (status = 400, description = "形式や値が不正（`invalid_request`）", body = Problem, content_type = "application/problem+json"),
        (status = 401, description = "未認証か期限切れ（`unauthorized`）", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "主催者でない（`forbidden`）", body = Problem, content_type = "application/problem+json"),
        (status = 503, description = "DB に接続できない（`unavailable`）", body = Problem, content_type = "application/problem+json"),
    ),
    security(("bearer" = []))
)]
pub async fn create_event(
    Organizer(organizer): Organizer,
    State(events): State<Events>,
    body: Result<Json<Object<CreateEventRequest>>, JsonRejection>,
) -> Result<(StatusCode, Json<EventResponse>), ApiError> {
    let Json(Object { fields: body }) = body?;
    let event = events.create(organizer, body.try_into()?).await?;
    Ok((StatusCode::CREATED, Json(event.into())))
}

/// イベントを取得する
#[utoipa::path(
    get,
    path = "/api/v1/events/{id}",
    params(("id" = Uuid, Path, description = "イベントの ID")),
    responses(
        (status = 200, description = "イベント", body = EventResponse),
        (status = 400, description = "形式や値が不正（`invalid_request`）", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "イベントがない（`not_found`）", body = Problem, content_type = "application/problem+json"),
        (status = 503, description = "DB に接続できない（`unavailable`）", body = Problem, content_type = "application/problem+json"),
    )
)]
pub async fn get_event(
    State(events): State<Events>,
    id: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<EventResponse>, ApiError> {
    let Path(id) = id?;
    Ok(Json(events.find(EventId(id)).await?.into()))
}

/// イベントを変更する
#[utoipa::path(
    patch,
    path = "/api/v1/events/{id}",
    params(("id" = Uuid, Path, description = "イベントの ID")),
    request_body = UpdateEventRequest,
    responses(
        (status = 200, description = "変更後のイベント", body = EventResponse),
        (status = 400, description = "形式や値が不正（`invalid_request`）", body = Problem, content_type = "application/problem+json"),
        (status = 401, description = "未認証か期限切れ（`unauthorized`）", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "所有者でない（`forbidden`）", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "イベントがない（`not_found`）", body = Problem, content_type = "application/problem+json"),
        (status = 503, description = "DB に接続できない（`unavailable`）", body = Problem, content_type = "application/problem+json"),
    ),
    security(("bearer" = []))
)]
pub async fn update_event(
    Organizer(actor): Organizer,
    State(events): State<Events>,
    id: Result<Path<Uuid>, PathRejection>,
    body: Result<Json<Object<UpdateEventRequest>>, JsonRejection>,
) -> Result<Json<EventResponse>, ApiError> {
    let Path(id) = id?;
    let Json(Object { fields: body }) = body?;
    let event = events.update(actor, EventId(id), body.try_into()?).await?;
    Ok(Json(event.into()))
}

/// イベントを開催枠ごと削除する
#[utoipa::path(
    delete,
    path = "/api/v1/events/{id}",
    params(("id" = Uuid, Path, description = "イベントの ID")),
    responses(
        (status = 204, description = "削除した"),
        (status = 400, description = "形式や値が不正（`invalid_request`）", body = Problem, content_type = "application/problem+json"),
        (status = 401, description = "未認証か期限切れ（`unauthorized`）", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "所有者でない（`forbidden`）", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "イベントがない（`not_found`）", body = Problem, content_type = "application/problem+json"),
        (status = 409, description = "中止した開催枠がある（`slot_cancelled`）", body = Problem, content_type = "application/problem+json"),
        (status = 503, description = "DB に接続できない（`unavailable`）", body = Problem, content_type = "application/problem+json"),
    ),
    security(("bearer" = []))
)]
pub async fn delete_event(
    Organizer(actor): Organizer,
    State(events): State<Events>,
    id: Result<Path<Uuid>, PathRejection>,
) -> Result<StatusCode, ApiError> {
    let Path(id) = id?;
    events.delete(actor, EventId(id)).await?;
    Ok(StatusCode::NO_CONTENT)
}
