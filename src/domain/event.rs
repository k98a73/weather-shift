use serde::{Deserialize, Deserializer};
use uuid::Uuid;

use crate::domain::user::{InvalidValue, Name, UserId};

#[derive(Clone, Copy)]
pub struct EventId(pub Uuid);

pub struct Event {
    pub id: EventId,
    pub organizer_id: UserId,
    pub details: EventDetails,
}

pub struct EventDetails {
    pub name: Name,
    pub description: Description,
    pub latitude: Latitude,
    pub longitude: Longitude,
    pub location_name: Option<LocationName>,
    pub max_precipitation_probability: Option<MaxPrecipitationProbability>,
    pub max_wind_speed_mps: Option<MaxWindSpeed>,
}

pub struct EventChanges {
    pub name: Change<Name>,
    pub description: Change<Description>,
    pub latitude: Change<Latitude>,
    pub longitude: Change<Longitude>,
    pub location_name: Change<Option<LocationName>>,
    pub max_precipitation_probability: Change<Option<MaxPrecipitationProbability>>,
    pub max_wind_speed_mps: Change<Option<MaxWindSpeed>>,
}

impl EventDetails {
    pub fn apply(self, changes: EventChanges) -> Self {
        Self {
            name: changes.name.or_keep(self.name),
            description: changes.description.or_keep(self.description),
            latitude: changes.latitude.or_keep(self.latitude),
            longitude: changes.longitude.or_keep(self.longitude),
            location_name: changes.location_name.or_keep(self.location_name),
            max_precipitation_probability: changes
                .max_precipitation_probability
                .or_keep(self.max_precipitation_probability),
            max_wind_speed_mps: changes.max_wind_speed_mps.or_keep(self.max_wind_speed_mps),
        }
    }
}

/// 部分更新の1項目。`null` は項目の省略ではなく値の指定なので、`T` が `Option` のときだけ受け付ける。
#[derive(Default)]
pub enum Change<T> {
    #[default]
    Keep,
    Set(T),
}

impl<T> Change<T> {
    pub fn try_map<U, E>(self, parse: impl FnOnce(T) -> Result<U, E>) -> Result<Change<U>, E> {
        match self {
            Self::Keep => Ok(Change::Keep),
            Self::Set(value) => parse(value).map(Change::Set),
        }
    }

    fn or_keep(self, current: T) -> T {
        match self {
            Self::Keep => current,
            Self::Set(value) => value,
        }
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Change<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        T::deserialize(deserializer).map(Self::Set)
    }
}

pub struct Description(String);

impl Description {
    pub fn parse(value: String) -> Result<Self, InvalidValue> {
        if value.chars().count() > 2000 || value.contains('\0') {
            return Err(InvalidValue(
                "description は2,000文字以内で指定してください。",
            ));
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

pub struct LocationName(String);

impl LocationName {
    pub fn parse(value: String) -> Result<Self, InvalidValue> {
        if value.chars().count() > 200 || value.contains('\0') {
            return Err(InvalidValue(
                "location_name は200文字以内で指定してください。",
            ));
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Copy)]
pub struct Latitude(f64);

impl Latitude {
    pub fn parse(value: f64) -> Result<Self, InvalidValue> {
        if !(-90.0..=90.0).contains(&value) {
            return Err(InvalidValue("latitude は-90〜90で指定してください。"));
        }
        Ok(Self(value))
    }

    pub fn degrees(self) -> f64 {
        self.0
    }
}

#[derive(Clone, Copy)]
pub struct Longitude(f64);

impl Longitude {
    pub fn parse(value: f64) -> Result<Self, InvalidValue> {
        if !(-180.0..=180.0).contains(&value) {
            return Err(InvalidValue("longitude は-180〜180で指定してください。"));
        }
        Ok(Self(value))
    }

    pub fn degrees(self) -> f64 {
        self.0
    }
}

#[derive(Clone, Copy)]
pub struct MaxPrecipitationProbability(u8);

impl MaxPrecipitationProbability {
    pub fn parse(value: i64) -> Result<Self, InvalidValue> {
        u8::try_from(value)
            .ok()
            .filter(|percent| *percent <= 100)
            .map(Self)
            .ok_or(InvalidValue(
                "max_precipitation_probability は0〜100の整数で指定してください。",
            ))
    }

    pub fn percent(self) -> u8 {
        self.0
    }
}

#[derive(Clone, Copy)]
pub struct MaxWindSpeed(f64);

impl MaxWindSpeed {
    pub fn parse(value: f64) -> Result<Self, InvalidValue> {
        if !(value > 0.0 && value <= 100.0) {
            return Err(InvalidValue(
                "max_wind_speed_mps は0より大きく100以下で指定してください。",
            ));
        }
        Ok(Self(value))
    }

    pub fn meters_per_second(self) -> f64 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn description_has_at_most_2000_characters() {
        assert!(Description::parse(String::new()).is_ok());
        assert!(Description::parse("あ".repeat(2000)).is_ok());
        assert!(Description::parse("あ".repeat(2001)).is_err());
        assert!(Description::parse("a\0b".to_owned()).is_err());
    }

    #[test]
    fn location_name_has_at_most_200_characters() {
        assert!(LocationName::parse("あ".repeat(200)).is_ok());
        assert!(LocationName::parse("あ".repeat(201)).is_err());
        assert!(LocationName::parse("a\0b".to_owned()).is_err());
    }

    #[test]
    fn latitude_is_within_90_degrees() {
        for valid in [-90.0, 0.0, 90.0] {
            assert!(Latitude::parse(valid).is_ok(), "{valid}");
        }
        for invalid in [-90.000_001, 90.000_001, f64::INFINITY, f64::NAN] {
            assert!(Latitude::parse(invalid).is_err(), "{invalid}");
        }
    }

    #[test]
    fn longitude_is_within_180_degrees() {
        for valid in [-180.0, 0.0, 180.0] {
            assert!(Longitude::parse(valid).is_ok(), "{valid}");
        }
        for invalid in [-180.000_001, 180.000_001, f64::NEG_INFINITY, f64::NAN] {
            assert!(Longitude::parse(invalid).is_err(), "{invalid}");
        }
    }

    #[test]
    fn max_precipitation_probability_is_0_to_100() {
        for valid in [0, 100] {
            assert!(MaxPrecipitationProbability::parse(valid).is_ok(), "{valid}");
        }
        for invalid in [-1, 101, 256] {
            assert!(
                MaxPrecipitationProbability::parse(invalid).is_err(),
                "{invalid}"
            );
        }
    }

    #[test]
    fn max_wind_speed_is_above_0_and_at_most_100() {
        for valid in [0.1, 100.0] {
            assert!(MaxWindSpeed::parse(valid).is_ok(), "{valid}");
        }
        for invalid in [-1.0, 0.0, 100.1, f64::NAN] {
            assert!(MaxWindSpeed::parse(invalid).is_err(), "{invalid}");
        }
    }
}
