use sqlx::FromRow;
use uuid::Uuid;

use super::{MigratedDatabase, Transaction};
use crate::domain::event::{
    Description, Event, EventDetails, EventId, Latitude, LocationName, Longitude,
    MaxPrecipitationProbability, MaxWindSpeed,
};
use crate::domain::user::{InvalidValue, Name, UserId};

#[derive(FromRow)]
struct EventRow {
    id: Uuid,
    organizer_id: Uuid,
    name: String,
    description: String,
    latitude: f64,
    longitude: f64,
    location_name: Option<String>,
    max_precipitation_probability: Option<i16>,
    max_wind_speed_mps: Option<f64>,
}

impl TryFrom<EventRow> for Event {
    type Error = sqlx::Error;

    fn try_from(row: EventRow) -> Result<Self, sqlx::Error> {
        let details = || {
            Ok(EventDetails {
                name: Name::parse(&row.name)?,
                description: Description::parse(row.description)?,
                latitude: Latitude::parse(row.latitude)?,
                longitude: Longitude::parse(row.longitude)?,
                location_name: row.location_name.map(LocationName::parse).transpose()?,
                max_precipitation_probability: row
                    .max_precipitation_probability
                    .map(|percent| MaxPrecipitationProbability::parse(percent.into()))
                    .transpose()?,
                max_wind_speed_mps: row
                    .max_wind_speed_mps
                    .map(MaxWindSpeed::parse)
                    .transpose()?,
            })
        };
        Ok(Self {
            id: EventId(row.id),
            organizer_id: UserId(row.organizer_id),
            details: details()
                .map_err(|InvalidValue(reason)| sqlx::Error::Decode(reason.into()))?,
        })
    }
}

impl MigratedDatabase {
    pub async fn find_event(&self, id: EventId) -> Result<Option<Event>, sqlx::Error> {
        sqlx::query_as::<_, EventRow>(
            "SELECT id, organizer_id, name, description, latitude, longitude, location_name,
                 max_precipitation_probability, max_wind_speed_mps
             FROM events
             WHERE id = $1",
        )
        .bind(id.0)
        .fetch_optional(&self.0)
        .await?
        .map(Event::try_from)
        .transpose()
    }

    pub async fn list_events_after(
        &self,
        after: EventId,
        limit: i64,
    ) -> Result<Vec<Event>, sqlx::Error> {
        sqlx::query_as::<_, EventRow>(
            "SELECT id, organizer_id, name, description, latitude, longitude, location_name,
                 max_precipitation_probability, max_wind_speed_mps
             FROM events
             WHERE id > $1 ORDER BY id LIMIT $2",
        )
        .bind(after.0)
        .bind(limit)
        .fetch_all(&self.0)
        .await?
        .into_iter()
        .map(Event::try_from)
        .collect()
    }
}

impl Transaction {
    /// ロックを待った場合は、先行する変更を反映した行を返す。
    pub async fn lock_event(&mut self, id: EventId) -> Result<Option<Event>, sqlx::Error> {
        sqlx::query_as::<_, EventRow>(
            "SELECT id, organizer_id, name, description, latitude, longitude, location_name,
                 max_precipitation_probability, max_wind_speed_mps
             FROM events
             WHERE id = $1 FOR NO KEY UPDATE",
        )
        .bind(id.0)
        .fetch_optional(&mut *self.0)
        .await?
        .map(Event::try_from)
        .transpose()
    }

    pub async fn insert_event(&mut self, event: &Event) -> Result<(), sqlx::Error> {
        let details = &event.details;
        sqlx::query(
            "INSERT INTO events (id, organizer_id, name, description, latitude, longitude,
                 location_name, max_precipitation_probability, max_wind_speed_mps, created_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, now())",
        )
        .bind(event.id.0)
        .bind(event.organizer_id.0)
        .bind(details.name.as_str())
        .bind(details.description.as_str())
        .bind(details.latitude.degrees())
        .bind(details.longitude.degrees())
        .bind(details.location_name.as_ref().map(LocationName::as_str))
        .bind(max_precipitation_percent(details))
        .bind(
            details
                .max_wind_speed_mps
                .map(MaxWindSpeed::meters_per_second),
        )
        .execute(&mut *self.0)
        .await?;
        Ok(())
    }

    pub async fn update_event(&mut self, event: &Event) -> Result<(), sqlx::Error> {
        let details = &event.details;
        sqlx::query(
            "UPDATE events
             SET name = $2, description = $3, latitude = $4, longitude = $5, location_name = $6,
                 max_precipitation_probability = $7, max_wind_speed_mps = $8
             WHERE id = $1",
        )
        .bind(event.id.0)
        .bind(details.name.as_str())
        .bind(details.description.as_str())
        .bind(details.latitude.degrees())
        .bind(details.longitude.degrees())
        .bind(details.location_name.as_ref().map(LocationName::as_str))
        .bind(max_precipitation_percent(details))
        .bind(
            details
                .max_wind_speed_mps
                .map(MaxWindSpeed::meters_per_second),
        )
        .execute(&mut *self.0)
        .await?;
        Ok(())
    }

    pub async fn delete_event(&mut self, id: EventId) -> Result<(), sqlx::Error> {
        sqlx::query("DELETE FROM events WHERE id = $1")
            .bind(id.0)
            .execute(&mut *self.0)
            .await?;
        Ok(())
    }
}

fn max_precipitation_percent(details: &EventDetails) -> Option<i16> {
    details
        .max_precipitation_probability
        .map(|probability| probability.percent().into())
}
