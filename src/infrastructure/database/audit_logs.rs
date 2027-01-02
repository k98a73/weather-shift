use uuid::Uuid;

use super::Transaction;
use crate::domain::event::EventId;
use crate::domain::event_slot::EventSlotId;
use crate::domain::user::UserId;

pub enum Action {
    Create,
    Update,
    Delete,
}

pub enum Target {
    Event(EventId),
    EventSlot(EventSlotId),
}

impl Transaction {
    pub async fn record_operation(
        &mut self,
        actor: UserId,
        action: Action,
        target: Target,
    ) -> Result<(), sqlx::Error> {
        let (target_type, target_id) = match target {
            Target::Event(EventId(id)) => ("event", id),
            Target::EventSlot(EventSlotId(id)) => ("event_slot", id),
        };
        let action = match action {
            Action::Create => "create",
            Action::Update => "update",
            Action::Delete => "delete",
        };
        sqlx::query(
            "INSERT INTO audit_logs (id, actor_id, action, target_type, target_id, detail, created_at)
             VALUES ($1, $2, $3, $4, $5, '{}', now())",
        )
        .bind(Uuid::now_v7())
        .bind(actor.0)
        .bind(format!("{target_type}.{action}"))
        .bind(target_type)
        .bind(target_id)
        .execute(&mut *self.0)
        .await?;
        Ok(())
    }

    pub async fn record_slot_deletions(
        &mut self,
        actor: UserId,
        slots: &[EventSlotId],
    ) -> Result<(), sqlx::Error> {
        let ids: Vec<Uuid> = slots.iter().map(|_| Uuid::now_v7()).collect();
        let targets: Vec<Uuid> = slots.iter().map(|slot| slot.0).collect();
        sqlx::query(
            "INSERT INTO audit_logs (id, actor_id, action, target_type, target_id, detail, created_at)
             SELECT id, $2, 'event_slot.delete', 'event_slot', target_id, '{}', now()
             FROM unnest($1::uuid[], $3::uuid[]) AS deleted (id, target_id)",
        )
        .bind(ids)
        .bind(actor.0)
        .bind(targets)
        .execute(&mut *self.0)
        .await?;
        Ok(())
    }
}
