use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use time::format_description::well_known::Rfc3339;
use time::{OffsetDateTime, UtcOffset};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::application::event_slots::EventSlots;
use crate::domain::event::{Change, EventId};
use crate::domain::event_slot::{
    Capacity, EventSlot, EventSlotChanges, EventSlotId, EventSlotPosition, SlotPeriod,
};
use crate::domain::user::InvalidValue;
use crate::presentation::authentication::Organizer;
use crate::presentation::error::{ApiError, Problem};
use crate::presentation::handlers::{Object, check_limit, default_limit};

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ListEventSlotsQuery {
    /// 1ページの件数
    #[serde(default = "default_limit")]
    #[param(minimum = 1, maximum = 100, default = 20)]
    limit: u8,
    /// 前のページの `next_cursor`。省略すると先頭から返す
    cursor: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct EventSlotResponse {
    id: Uuid,
    event_id: Uuid,
    #[schema(format = DateTime)]
    starts_at: String,
    #[schema(format = DateTime)]
    ends_at: String,
    capacity: u16,
    /// 残席数
    available: i32,
    #[schema(required, format = DateTime)]
    cancelled_at: Option<String>,
}

impl From<EventSlot> for EventSlotResponse {
    fn from(slot: EventSlot) -> Self {
        Self {
            id: slot.id.0,
            event_id: slot.event_id.0,
            starts_at: format_timestamp(slot.period.starts_at()),
            ends_at: format_timestamp(slot.period.ends_at()),
            capacity: slot.capacity.seats(),
            available: slot.available(),
            cancelled_at: slot.cancelled_at.map(format_timestamp),
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct EventSlotListResponse {
    items: Vec<EventSlotResponse>,
    /// 次のページの `cursor`。最後のページでは `null`
    #[schema(required)]
    next_cursor: Option<String>,
}

#[derive(Deserialize, ToSchema)]
pub struct CreateEventSlotRequest {
    /// 現在より後
    #[schema(format = DateTime, example = "2030-05-01T01:00:00Z")]
    starts_at: String,
    /// `starts_at` より後で、7日以内
    #[schema(format = DateTime, example = "2030-05-02T01:00:00Z")]
    ends_at: String,
    #[schema(minimum = 1, maximum = 10000, example = 20)]
    capacity: i64,
}

impl TryFrom<CreateEventSlotRequest> for (SlotPeriod, Capacity) {
    type Error = InvalidValue;

    fn try_from(request: CreateEventSlotRequest) -> Result<Self, InvalidValue> {
        let starts_at = parse_timestamp(&request.starts_at)?;
        let ends_at = parse_timestamp(&request.ends_at)?;
        Ok((
            SlotPeriod::parse(starts_at, ends_at)?,
            Capacity::parse(request.capacity)?,
        ))
    }
}

/// 省略した項目は変更しない。`null` は400。日時を変えるときは、変更後の開始が現在より後で、
/// 長さが7日以内であること
#[derive(Deserialize, ToSchema)]
pub struct UpdateEventSlotRequest {
    #[serde(default)]
    #[schema(value_type = String, format = DateTime, example = "2030-05-01T01:00:00Z")]
    starts_at: Change<String>,
    #[serde(default)]
    #[schema(value_type = String, format = DateTime, example = "2030-05-02T01:00:00Z")]
    ends_at: Change<String>,
    #[serde(default)]
    #[schema(value_type = i64, minimum = 1, maximum = 10000, example = 20)]
    capacity: Change<i64>,
}

impl TryFrom<UpdateEventSlotRequest> for EventSlotChanges {
    type Error = InvalidValue;

    fn try_from(request: UpdateEventSlotRequest) -> Result<Self, InvalidValue> {
        Ok(Self {
            starts_at: request.starts_at.try_map(|value| parse_timestamp(&value))?,
            ends_at: request.ends_at.try_map(|value| parse_timestamp(&value))?,
            capacity: request.capacity.try_map(Capacity::parse)?,
        })
    }
}

/// UTC に直し、DB に保存できるマイクロ秒の精度に揃える。
fn parse_timestamp(value: &str) -> Result<OffsetDateTime, InvalidValue> {
    OffsetDateTime::parse(value, &Rfc3339)
        .ok()
        .and_then(|instant| instant.checked_to_offset(UtcOffset::UTC))
        .map(OffsetDateTime::truncate_to_microsecond)
        .ok_or(InvalidValue("日時は RFC 3339 の形式で指定してください。"))
}

fn format_timestamp(instant: OffsetDateTime) -> String {
    instant
        .format(&Rfc3339)
        .expect("stored timestamps are in UTC and between now and the year 9999")
}

fn parse_cursor(cursor: &str) -> Result<EventSlotPosition, ApiError> {
    cursor
        .split_once('_')
        .and_then(|(starts_at, id)| {
            Some(EventSlotPosition {
                starts_at: parse_timestamp(starts_at).ok()?,
                id: EventSlotId(Uuid::try_parse(id).ok()?),
            })
        })
        .ok_or(ApiError::InvalidRequest(
            "cursor の形式が正しくありません。",
        ))
}

fn format_cursor(position: &EventSlotPosition) -> String {
    format!("{}_{}", format_timestamp(position.starts_at), position.id.0)
}

/// イベントの開催枠を開始日時の順に一覧する
#[utoipa::path(
    get,
    path = "/api/v1/events/{id}/slots",
    params(("id" = Uuid, Path, description = "イベントの ID"), ListEventSlotsQuery),
    responses(
        (status = 200, description = "開催枠の1ページ", body = EventSlotListResponse),
        (status = 400, description = "形式や値が不正（`invalid_request`）", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "イベントがない（`not_found`）", body = Problem, content_type = "application/problem+json"),
        (status = 503, description = "DB に接続できない（`unavailable`）", body = Problem, content_type = "application/problem+json"),
    )
)]
pub async fn list_event_slots(
    State(event_slots): State<EventSlots>,
    id: Result<Path<Uuid>, PathRejection>,
    query: Result<Query<ListEventSlotsQuery>, QueryRejection>,
) -> Result<Json<EventSlotListResponse>, ApiError> {
    let Path(id) = id?;
    let Query(ListEventSlotsQuery { limit, cursor }) = query?;
    let cursor = cursor.as_deref().map(parse_cursor).transpose()?;
    let page = event_slots
        .list(EventId(id), cursor, check_limit(limit)?)
        .await?;
    Ok(Json(EventSlotListResponse {
        items: page
            .items
            .into_iter()
            .map(EventSlotResponse::from)
            .collect(),
        next_cursor: page.next_cursor.as_ref().map(format_cursor),
    }))
}

/// イベントに開催枠を追加する
#[utoipa::path(
    post,
    path = "/api/v1/events/{id}/slots",
    params(("id" = Uuid, Path, description = "イベントの ID")),
    request_body = CreateEventSlotRequest,
    responses(
        (status = 201, description = "追加した開催枠", body = EventSlotResponse),
        (status = 400, description = "形式や値が不正（`invalid_request`）", body = Problem, content_type = "application/problem+json"),
        (status = 401, description = "未認証か期限切れ（`unauthorized`）", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "所有者でない（`forbidden`）", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "イベントがない（`not_found`）", body = Problem, content_type = "application/problem+json"),
        (status = 503, description = "DB に接続できない（`unavailable`）", body = Problem, content_type = "application/problem+json"),
    ),
    security(("bearer" = []))
)]
pub async fn create_event_slot(
    Organizer(actor): Organizer,
    State(event_slots): State<EventSlots>,
    id: Result<Path<Uuid>, PathRejection>,
    body: Result<Json<Object<CreateEventSlotRequest>>, JsonRejection>,
) -> Result<(StatusCode, Json<EventSlotResponse>), ApiError> {
    let Path(id) = id?;
    let Json(Object { fields: body }) = body?;
    let (period, capacity) = body.try_into()?;
    let slot = event_slots
        .create(actor, EventId(id), period, capacity)
        .await?;
    Ok((StatusCode::CREATED, Json(slot.into())))
}

/// 開催枠を取得する
#[utoipa::path(
    get,
    path = "/api/v1/slots/{id}",
    params(("id" = Uuid, Path, description = "開催枠の ID")),
    responses(
        (status = 200, description = "開催枠", body = EventSlotResponse),
        (status = 400, description = "形式や値が不正（`invalid_request`）", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "開催枠がない（`not_found`）", body = Problem, content_type = "application/problem+json"),
        (status = 503, description = "DB に接続できない（`unavailable`）", body = Problem, content_type = "application/problem+json"),
    )
)]
pub async fn get_event_slot(
    State(event_slots): State<EventSlots>,
    id: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<EventSlotResponse>, ApiError> {
    let Path(id) = id?;
    Ok(Json(event_slots.find(EventSlotId(id)).await?.into()))
}

/// 開催枠を変更する
#[utoipa::path(
    patch,
    path = "/api/v1/slots/{id}",
    params(("id" = Uuid, Path, description = "開催枠の ID")),
    request_body = UpdateEventSlotRequest,
    responses(
        (status = 200, description = "変更後の開催枠", body = EventSlotResponse),
        (status = 400, description = "形式や値が不正（`invalid_request`）", body = Problem, content_type = "application/problem+json"),
        (status = 401, description = "未認証か期限切れ（`unauthorized`）", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "所有者でない（`forbidden`）", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "開催枠がない（`not_found`）", body = Problem, content_type = "application/problem+json"),
        (status = 409, description = "終了した開催枠の日時は変更できない（`invalid_state`）", body = Problem, content_type = "application/problem+json"),
        (status = 503, description = "DB に接続できない（`unavailable`）", body = Problem, content_type = "application/problem+json"),
    ),
    security(("bearer" = []))
)]
pub async fn update_event_slot(
    Organizer(actor): Organizer,
    State(event_slots): State<EventSlots>,
    id: Result<Path<Uuid>, PathRejection>,
    body: Result<Json<Object<UpdateEventSlotRequest>>, JsonRejection>,
) -> Result<Json<EventSlotResponse>, ApiError> {
    let Path(id) = id?;
    let Json(Object { fields: body }) = body?;
    let slot = event_slots
        .update(actor, EventSlotId(id), body.try_into()?)
        .await?;
    Ok(Json(slot.into()))
}

/// 開催枠を削除する
#[utoipa::path(
    delete,
    path = "/api/v1/slots/{id}",
    params(("id" = Uuid, Path, description = "開催枠の ID")),
    responses(
        (status = 204, description = "削除した"),
        (status = 400, description = "形式や値が不正（`invalid_request`）", body = Problem, content_type = "application/problem+json"),
        (status = 401, description = "未認証か期限切れ（`unauthorized`）", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "所有者でない（`forbidden`）", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "開催枠がない（`not_found`）", body = Problem, content_type = "application/problem+json"),
        (status = 409, description = "中止した開催枠は削除できない（`slot_cancelled`）", body = Problem, content_type = "application/problem+json"),
        (status = 503, description = "DB に接続できない（`unavailable`）", body = Problem, content_type = "application/problem+json"),
    ),
    security(("bearer" = []))
)]
pub async fn delete_event_slot(
    Organizer(actor): Organizer,
    State(event_slots): State<EventSlots>,
    id: Result<Path<Uuid>, PathRejection>,
) -> Result<StatusCode, ApiError> {
    let Path(id) = id?;
    event_slots.delete(actor, EventSlotId(id)).await?;
    Ok(StatusCode::NO_CONTENT)
}
