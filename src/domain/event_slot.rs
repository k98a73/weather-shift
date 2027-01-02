use time::{Duration, OffsetDateTime};
use uuid::Uuid;

use crate::domain::event::{Change, EventId};
use crate::domain::user::InvalidValue;

#[derive(Clone, Copy)]
pub struct EventSlotId(pub Uuid);

pub struct EventSlot {
    pub id: EventSlotId,
    pub event_id: EventId,
    pub period: SlotPeriod,
    pub capacity: Capacity,
    pub reserved_count: i32,
    pub cancelled_at: Option<OffsetDateTime>,
}

/// 一覧での位置。並び順の値をすべて持つため、指す開催枠が削除されても続きを読める。
pub struct EventSlotPosition {
    pub starts_at: OffsetDateTime,
    pub id: EventSlotId,
}

impl EventSlotPosition {
    /// 開催枠は作成した時点より後に始まるため、どの開催枠よりも前になる。
    pub const BEFORE_ALL: Self = Self {
        starts_at: OffsetDateTime::UNIX_EPOCH,
        id: EventSlotId(Uuid::nil()),
    };
}

pub struct EventSlotChanges {
    pub starts_at: Change<OffsetDateTime>,
    pub ends_at: Change<OffsetDateTime>,
    pub capacity: Change<Capacity>,
}

#[derive(Debug)]
pub enum EventSlotChangeError {
    Ended,
    Invalid(InvalidValue),
}

impl From<InvalidValue> for EventSlotChangeError {
    fn from(error: InvalidValue) -> Self {
        Self::Invalid(error)
    }
}

impl EventSlot {
    pub fn position(&self) -> EventSlotPosition {
        EventSlotPosition {
            starts_at: self.period.starts_at,
            id: self.id,
        }
    }

    pub fn available(&self) -> i32 {
        i32::from(self.capacity.seats()) - self.reserved_count
    }

    pub fn apply(
        self,
        changes: EventSlotChanges,
        now: OffsetDateTime,
    ) -> Result<Self, EventSlotChangeError> {
        let starts_at = changes.starts_at.or_keep(self.period.starts_at);
        let ends_at = changes.ends_at.or_keep(self.period.ends_at);
        let period = if (starts_at, ends_at) == (self.period.starts_at, self.period.ends_at) {
            self.period
        } else if self.period.ends_at <= now {
            return Err(EventSlotChangeError::Ended);
        } else {
            SlotPeriod::parse(starts_at, ends_at)?.starting_after(now)?
        };
        Ok(Self {
            period,
            capacity: changes.capacity.or_keep(self.capacity),
            ..self
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SlotPeriod {
    starts_at: OffsetDateTime,
    ends_at: OffsetDateTime,
}

impl SlotPeriod {
    pub fn parse(starts_at: OffsetDateTime, ends_at: OffsetDateTime) -> Result<Self, InvalidValue> {
        if starts_at >= ends_at || ends_at - starts_at > Duration::days(7) {
            return Err(InvalidValue(
                "ends_at は starts_at より後、7日以内で指定してください。",
            ));
        }
        Ok(Self { starts_at, ends_at })
    }

    pub fn starting_after(self, now: OffsetDateTime) -> Result<Self, InvalidValue> {
        if self.starts_at <= now {
            return Err(InvalidValue("starts_at は現在より後で指定してください。"));
        }
        Ok(self)
    }

    pub fn starts_at(self) -> OffsetDateTime {
        self.starts_at
    }

    pub fn ends_at(self) -> OffsetDateTime {
        self.ends_at
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Capacity(u16);

impl Capacity {
    pub fn parse(value: i64) -> Result<Self, InvalidValue> {
        u16::try_from(value)
            .ok()
            .filter(|seats| (1..=10_000).contains(seats))
            .map(Self)
            .ok_or(InvalidValue(
                "capacity は1〜10,000の整数で指定してください。",
            ))
    }

    pub fn seats(self) -> u16 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MICROSECOND: Duration = Duration::microseconds(1);

    fn at(hour: i64) -> OffsetDateTime {
        OffsetDateTime::UNIX_EPOCH + Duration::hours(hour)
    }

    fn slot() -> EventSlot {
        EventSlot {
            id: EventSlotId(Uuid::nil()),
            event_id: EventId(Uuid::nil()),
            period: SlotPeriod::parse(at(10), at(12)).unwrap(),
            capacity: Capacity::parse(10).unwrap(),
            reserved_count: 3,
            cancelled_at: None,
        }
    }

    fn change_dates(
        starts_at: Change<OffsetDateTime>,
        ends_at: Change<OffsetDateTime>,
        now: OffsetDateTime,
    ) -> Result<SlotPeriod, EventSlotChangeError> {
        let changes = EventSlotChanges {
            starts_at,
            ends_at,
            capacity: Change::Keep,
        };
        slot().apply(changes, now).map(|slot| slot.period)
    }

    #[test]
    fn period_is_longer_than_zero_and_at_most_7_days() {
        let week = at(7 * 24);
        for valid in [at(0) + MICROSECOND, week] {
            assert!(SlotPeriod::parse(at(0), valid).is_ok(), "{valid}");
        }
        for invalid in [at(-1), at(0), week + MICROSECOND] {
            assert!(SlotPeriod::parse(at(0), invalid).is_err(), "{invalid}");
        }
    }

    #[test]
    fn period_starts_strictly_after_now() {
        let period = SlotPeriod::parse(at(10), at(12)).unwrap();
        assert!(period.starting_after(at(10) - MICROSECOND).is_ok());
        assert!(period.starting_after(at(10)).is_err());
    }

    #[test]
    fn capacity_is_1_to_10000() {
        for valid in [1, 10_000] {
            assert!(Capacity::parse(valid).is_ok(), "{valid}");
        }
        for invalid in [-1, 0, 10_001, 65_537] {
            assert!(Capacity::parse(invalid).is_err(), "{invalid}");
        }
    }

    #[test]
    fn available_excludes_reserved_seats() {
        assert_eq!(slot().available(), 7);
    }

    #[test]
    fn dates_can_change_until_the_slot_ends() {
        let change = |now| change_dates(Change::Set(at(13)), Change::Set(at(14)), now);
        let changed = change(at(12) - MICROSECOND).unwrap();
        assert_eq!((changed.starts_at(), changed.ends_at()), (at(13), at(14)));
        assert!(matches!(change(at(12)), Err(EventSlotChangeError::Ended)));
    }

    #[test]
    fn changed_dates_are_checked_together_with_the_kept_ones() {
        let changed = change_dates(Change::Keep, Change::Set(at(11)), at(0)).unwrap();
        assert_eq!((changed.starts_at(), changed.ends_at()), (at(10), at(11)));
        for (reason, starts_at, ends_at, now) in [
            ("no length", Change::Keep, Change::Set(at(10)), at(0)),
            ("no length", Change::Set(at(12)), Change::Keep, at(0)),
            ("already started", Change::Keep, Change::Set(at(13)), at(10)),
        ] {
            let result = change_dates(starts_at, ends_at, now);
            assert!(
                matches!(result, Err(EventSlotChangeError::Invalid(_))),
                "{reason}"
            );
        }
    }

    #[test]
    fn unchanged_dates_are_accepted_after_the_end() {
        let changes = EventSlotChanges {
            starts_at: Change::Set(at(10)),
            ends_at: Change::Keep,
            capacity: Change::Set(Capacity::parse(20).unwrap()),
        };
        let slot_after = slot().apply(changes, at(100)).ok().unwrap();
        assert_eq!(slot_after.available(), 17);
        assert_eq!(slot_after.period, slot().period);
    }
}
