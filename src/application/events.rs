use uuid::Uuid;

use crate::application::check_health::DatabaseUnavailable;
use crate::application::event_slots::ensure_deletable;
use crate::domain::event::{Event, EventChanges, EventDetails, EventId};
use crate::domain::event_slot::EventSlotChangeError;
use crate::domain::user::{InvalidValue, UserId};
use crate::infrastructure::database::audit_logs::{Action, Target};
use crate::infrastructure::database::{MigratedDatabase, Transaction};

#[derive(Clone)]
pub struct Events {
    database: MigratedDatabase,
}

pub struct EventPage {
    pub items: Vec<Event>,
    pub next_cursor: Option<EventId>,
}

pub enum EventError {
    NotFound,
    NotOwner,
    SlotCancelled,
    SlotEnded,
    InvalidValue(InvalidValue),
    Database(DatabaseUnavailable),
}

impl From<sqlx::Error> for EventError {
    fn from(error: sqlx::Error) -> Self {
        Self::Database(error.into())
    }
}

impl From<InvalidValue> for EventError {
    fn from(error: InvalidValue) -> Self {
        Self::InvalidValue(error)
    }
}

impl From<EventSlotChangeError> for EventError {
    fn from(error: EventSlotChangeError) -> Self {
        match error {
            EventSlotChangeError::Ended => Self::SlotEnded,
            EventSlotChangeError::Invalid(error) => error.into(),
        }
    }
}

impl Events {
    pub fn new(database: MigratedDatabase) -> Self {
        Self { database }
    }

    pub async fn list(
        &self,
        cursor: Option<EventId>,
        limit: u8,
    ) -> Result<EventPage, DatabaseUnavailable> {
        let after = cursor.unwrap_or(EventId(Uuid::nil()));
        let mut items = self
            .database
            .list_events_after(after, i64::from(limit) + 1)
            .await?;
        let mut next_cursor = None;
        if items.len() > usize::from(limit) {
            items.truncate(limit.into());
            next_cursor = items.last().map(|event| event.id);
        }
        Ok(EventPage { items, next_cursor })
    }

    pub async fn find(&self, id: EventId) -> Result<Event, EventError> {
        self.database
            .find_event(id)
            .await?
            .ok_or(EventError::NotFound)
    }

    pub async fn create(
        &self,
        organizer: UserId,
        details: EventDetails,
    ) -> Result<Event, DatabaseUnavailable> {
        let event = Event {
            id: EventId(Uuid::now_v7()),
            organizer_id: organizer,
            details,
        };
        let mut transaction = self.database.begin().await?;
        transaction.insert_event(&event).await?;
        transaction
            .record_operation(organizer, Action::Create, Target::Event(event.id))
            .await?;
        transaction.commit().await?;
        Ok(event)
    }

    pub async fn update(
        &self,
        actor: UserId,
        id: EventId,
        changes: EventChanges,
    ) -> Result<Event, EventError> {
        let mut transaction = self.database.begin().await?;
        let mut event = lock_owned_event(&mut transaction, actor, id).await?;
        event.details = event.details.apply(changes);
        transaction.update_event(&event).await?;
        transaction
            .record_operation(actor, Action::Update, Target::Event(id))
            .await?;
        transaction.commit().await?;
        Ok(event)
    }

    pub async fn delete(&self, actor: UserId, id: EventId) -> Result<(), EventError> {
        let mut transaction = self.database.begin().await?;
        lock_owned_event(&mut transaction, actor, id).await?;
        let slots = transaction.lock_event_slots_of(id).await?;
        let mut slot_ids = Vec::with_capacity(slots.len());
        for (slot_id, is_cancelled) in slots {
            ensure_deletable(is_cancelled)?;
            slot_ids.push(slot_id);
        }
        transaction.delete_event_slots_of(id).await?;
        transaction.record_slot_deletions(actor, &slot_ids).await?;
        transaction.delete_event(id).await?;
        transaction
            .record_operation(actor, Action::Delete, Target::Event(id))
            .await?;
        transaction.commit().await?;
        Ok(())
    }
}

pub async fn lock_owned_event(
    transaction: &mut Transaction,
    actor: UserId,
    id: EventId,
) -> Result<Event, EventError> {
    let event = transaction
        .lock_event(id)
        .await?
        .ok_or(EventError::NotFound)?;
    if event.organizer_id != actor {
        return Err(EventError::NotOwner);
    }
    Ok(event)
}
