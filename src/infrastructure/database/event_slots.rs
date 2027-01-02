use sqlx::{FromRow, Row};
use time::OffsetDateTime;
use uuid::Uuid;

use super::{MigratedDatabase, Transaction};
use crate::domain::event::EventId;
use crate::domain::event_slot::{Capacity, EventSlot, EventSlotId, EventSlotPosition, SlotPeriod};
use crate::domain::user::InvalidValue;

#[derive(FromRow)]
struct EventSlotRow {
    id: Uuid,
    event_id: Uuid,
    starts_at: OffsetDateTime,
    ends_at: OffsetDateTime,
    capacity: i32,
    reserved_count: i32,
    cancelled_at: Option<OffsetDateTime>,
}

impl TryFrom<EventSlotRow> for EventSlot {
    type Error = sqlx::Error;

    fn try_from(row: EventSlotRow) -> Result<Self, sqlx::Error> {
        let decode = |InvalidValue(reason)| sqlx::Error::Decode(reason.into());
        Ok(Self {
            id: EventSlotId(row.id),
            event_id: EventId(row.event_id),
            period: SlotPeriod::parse(row.starts_at, row.ends_at).map_err(decode)?,
            capacity: Capacity::parse(row.capacity.into()).map_err(decode)?,
            reserved_count: row.reserved_count,
            cancelled_at: row.cancelled_at,
        })
    }
}

impl MigratedDatabase {
    pub async fn find_event_slot(&self, id: EventSlotId) -> Result<Option<EventSlot>, sqlx::Error> {
        sqlx::query_as::<_, EventSlotRow>(
            "SELECT id, event_id, starts_at, ends_at, capacity, reserved_count, cancelled_at
             FROM event_slots
             WHERE id = $1",
        )
        .bind(id.0)
        .fetch_optional(&self.0)
        .await?
        .map(EventSlot::try_from)
        .transpose()
    }

    pub async fn list_event_slots_after(
        &self,
        event_id: EventId,
        after: EventSlotPosition,
        limit: i64,
    ) -> Result<Option<Vec<EventSlot>>, sqlx::Error> {
        let rows = sqlx::query(
            "SELECT s.*
             FROM events e
             LEFT JOIN LATERAL (
                 SELECT id, event_id, starts_at, ends_at, capacity, reserved_count, cancelled_at
                 FROM event_slots
                 WHERE event_id = e.id AND (starts_at, id) > ($2, $3)
                 ORDER BY starts_at, id LIMIT $4
             ) s ON true
             WHERE e.id = $1
             ORDER BY s.starts_at, s.id",
        )
        .bind(event_id.0)
        .bind(after.starts_at)
        .bind(after.id.0)
        .bind(limit)
        .fetch_all(&self.0)
        .await?;
        let Some(first) = rows.first() else {
            return Ok(None);
        };
        if first.try_get::<Option<Uuid>, _>("id")?.is_none() {
            return Ok(Some(Vec::new()));
        }
        rows.iter()
            .map(|row| EventSlotRow::from_row(row)?.try_into())
            .collect::<Result<_, _>>()
            .map(Some)
    }
}

impl Transaction {
    /// ロックを待った場合は、先行する変更を反映した行を返す。
    pub async fn lock_event_slot(
        &mut self,
        id: EventSlotId,
    ) -> Result<Option<EventSlot>, sqlx::Error> {
        sqlx::query_as::<_, EventSlotRow>(
            "SELECT id, event_id, starts_at, ends_at, capacity, reserved_count, cancelled_at
             FROM event_slots
             WHERE id = $1 FOR UPDATE",
        )
        .bind(id.0)
        .fetch_optional(&mut *self.0)
        .await?
        .map(EventSlot::try_from)
        .transpose()
    }

    pub async fn lock_event_slots_of(
        &mut self,
        event_id: EventId,
    ) -> Result<Vec<(EventSlotId, bool)>, sqlx::Error> {
        sqlx::query(
            "SELECT id, cancelled_at IS NOT NULL AS is_cancelled
             FROM event_slots
             WHERE event_id = $1 ORDER BY id FOR UPDATE",
        )
        .bind(event_id.0)
        .try_map(|row: sqlx::postgres::PgRow| {
            Ok((
                EventSlotId(row.try_get("id")?),
                row.try_get("is_cancelled")?,
            ))
        })
        .fetch_all(&mut *self.0)
        .await
    }

    pub async fn insert_event_slot(&mut self, slot: &EventSlot) -> Result<(), sqlx::Error> {
        sqlx::query(
            "INSERT INTO event_slots (id, event_id, starts_at, ends_at, capacity, reserved_count,
                 cancelled_at, created_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, now())",
        )
        .bind(slot.id.0)
        .bind(slot.event_id.0)
        .bind(slot.period.starts_at())
        .bind(slot.period.ends_at())
        .bind(i32::from(slot.capacity.seats()))
        .bind(slot.reserved_count)
        .bind(slot.cancelled_at)
        .execute(&mut *self.0)
        .await?;
        Ok(())
    }

    pub async fn update_event_slot(&mut self, slot: &EventSlot) -> Result<(), sqlx::Error> {
        sqlx::query(
            "UPDATE event_slots SET starts_at = $2, ends_at = $3, capacity = $4 WHERE id = $1",
        )
        .bind(slot.id.0)
        .bind(slot.period.starts_at())
        .bind(slot.period.ends_at())
        .bind(i32::from(slot.capacity.seats()))
        .execute(&mut *self.0)
        .await?;
        Ok(())
    }

    pub async fn delete_event_slot(&mut self, id: EventSlotId) -> Result<(), sqlx::Error> {
        sqlx::query("DELETE FROM event_slots WHERE id = $1")
            .bind(id.0)
            .execute(&mut *self.0)
            .await?;
        Ok(())
    }

    pub async fn delete_event_slots_of(&mut self, event_id: EventId) -> Result<(), sqlx::Error> {
        sqlx::query("DELETE FROM event_slots WHERE event_id = $1")
            .bind(event_id.0)
            .execute(&mut *self.0)
            .await?;
        Ok(())
    }
}
