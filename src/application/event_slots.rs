use uuid::Uuid;

use crate::application::events::{EventError, lock_owned_event};
use crate::domain::event::EventId;
use crate::domain::event_slot::{
    Capacity, EventSlot, EventSlotChanges, EventSlotId, EventSlotPosition, SlotPeriod,
};
use crate::domain::user::UserId;
use crate::infrastructure::database::audit_logs::{Action, Target};
use crate::infrastructure::database::{MigratedDatabase, Transaction};

#[derive(Clone)]
pub struct EventSlots {
    database: MigratedDatabase,
}

pub struct EventSlotPage {
    pub items: Vec<EventSlot>,
    pub next_cursor: Option<EventSlotPosition>,
}

impl EventSlots {
    pub fn new(database: MigratedDatabase) -> Self {
        Self { database }
    }

    pub async fn list(
        &self,
        event_id: EventId,
        cursor: Option<EventSlotPosition>,
        limit: u8,
    ) -> Result<EventSlotPage, EventError> {
        self.database
            .find_event(event_id)
            .await?
            .ok_or(EventError::NotFound)?;
        let after = cursor.unwrap_or(EventSlotPosition::BEFORE_ALL);
        let mut items = self
            .database
            .list_event_slots_after(event_id, after, i64::from(limit) + 1)
            .await?;
        let mut next_cursor = None;
        if items.len() > usize::from(limit) {
            items.truncate(limit.into());
            next_cursor = items.last().map(EventSlot::position);
        }
        Ok(EventSlotPage { items, next_cursor })
    }

    pub async fn find(&self, id: EventSlotId) -> Result<EventSlot, EventError> {
        self.database
            .find_event_slot(id)
            .await?
            .ok_or(EventError::NotFound)
    }

    pub async fn create(
        &self,
        actor: UserId,
        event_id: EventId,
        period: SlotPeriod,
        capacity: Capacity,
    ) -> Result<EventSlot, EventError> {
        let mut transaction = self.database.begin().await?;
        lock_owned_event(&mut transaction, actor, event_id).await?;
        let now = transaction.clock_timestamp().await?;
        let slot = EventSlot {
            id: EventSlotId(Uuid::now_v7()),
            event_id,
            period: period.starting_after(now)?,
            capacity,
            reserved_count: 0,
            cancelled_at: None,
        };
        transaction.insert_event_slot(&slot).await?;
        transaction
            .record_operation(actor, Action::Create, Target::EventSlot(slot.id))
            .await?;
        transaction.commit().await?;
        Ok(slot)
    }

    pub async fn update(
        &self,
        actor: UserId,
        id: EventSlotId,
        changes: EventSlotChanges,
    ) -> Result<EventSlot, EventError> {
        let (mut transaction, slot) = self.lock_owned_slot(actor, id).await?;
        let now = transaction.clock_timestamp().await?;
        let slot = slot.apply(changes, now)?;
        transaction.update_event_slot(&slot).await?;
        transaction
            .record_operation(actor, Action::Update, Target::EventSlot(id))
            .await?;
        transaction.commit().await?;
        Ok(slot)
    }

    pub async fn delete(&self, actor: UserId, id: EventSlotId) -> Result<(), EventError> {
        let (mut transaction, slot) = self.lock_owned_slot(actor, id).await?;
        delete_locked_slot(&mut transaction, actor, &slot).await?;
        transaction.commit().await?;
        Ok(())
    }

    async fn lock_owned_slot(
        &self,
        actor: UserId,
        id: EventSlotId,
    ) -> Result<(Transaction, EventSlot), EventError> {
        // 開催枠のイベントは変わらないため、ロックする前に読める。
        let event_id = self.find(id).await?.event_id;
        let mut transaction = self.database.begin().await?;
        lock_owned_event(&mut transaction, actor, event_id).await?;
        let slot = transaction
            .lock_event_slot(id)
            .await?
            .ok_or(EventError::NotFound)?;
        Ok((transaction, slot))
    }
}

pub async fn delete_locked_slot(
    transaction: &mut Transaction,
    actor: UserId,
    slot: &EventSlot,
) -> Result<(), EventError> {
    if slot.cancelled_at.is_some() {
        return Err(EventError::SlotCancelled);
    }
    transaction.delete_event_slot(slot.id).await?;
    transaction
        .record_operation(actor, Action::Delete, Target::EventSlot(slot.id))
        .await?;
    Ok(())
}
