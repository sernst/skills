//! UTC timestamps shared by persisted metadata and backup output.

use serde::{Deserialize, Deserializer, Serializer, de::Error as _};
use time::{OffsetDateTime, UtcDateTime, format_description::well_known::Rfc3339};

pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<UtcDateTime, D::Error> {
    let text = String::deserialize(deserializer)?;
    OffsetDateTime::parse(&text, &Rfc3339)
        .map_err(D::Error::custom)?
        .checked_to_utc()
        .ok_or_else(|| D::Error::custom("timestamp outside UTC range"))
}

pub(crate) fn serialize<S: Serializer>(
    instant: &UtcDateTime,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(&rfc3339(*instant))
}

/// Match the legacy writer's whole seconds or groups of three fractional digits.
pub(crate) fn rfc3339(instant: UtcDateTime) -> String {
    let nanos = instant.nanosecond();
    let fraction = if nanos == 0 {
        String::new()
    } else if nanos.is_multiple_of(1_000_000) {
        format!(".{:03}", instant.millisecond())
    } else if nanos.is_multiple_of(1_000) {
        format!(".{:06}", instant.microsecond())
    } else {
        format!(".{nanos:09}")
    };
    format!("{}T{}{}Z", instant.date(), hms(instant), fraction)
}

fn hms(instant: UtcDateTime) -> String {
    let (hour, minute, second) = instant.as_hms();
    format!("{hour:02}:{minute:02}:{second:02}")
}

pub(crate) fn backup_display(instant: UtcDateTime) -> String {
    format!("{} {}Z", instant.date(), hms(instant))
}

pub(crate) fn backup_id(instant: UtcDateTime) -> String {
    let (year, month, day) = instant.to_calendar_date();
    let (hour, minute, second, millis) = instant.as_hms_milli();
    format!(
        "{year:04}{:02}{day:02}T{hour:02}{minute:02}{second:02}.{millis:03}Z",
        u8::from(month)
    )
}
