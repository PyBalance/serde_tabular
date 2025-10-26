//! Excel-specific deserializers using calamine::Data
//!
//! These leverage Excel's native type information before falling back to string parsing

use calamine::{Data, DataType};
use serde::{Deserialize, Deserializer};
use chrono::{Duration, NaiveDate, NaiveDateTime, NaiveTime};
use crate::parsers;

/// Deserialize f64 with Excel-native type support + loose parsing fallback
///
/// Returns `Option<f64>`. First tries Excel's native numeric type,
/// then falls back to loose string parsing.
///
/// # Examples
/// ```rust,ignore
/// use serde::Deserialize;
/// use serde_tabular::excel::deserializers::deserialize_as_f64_loose_or_none;
///
/// #[derive(Deserialize)]
/// struct Record {
///     #[serde(deserialize_with = "deserialize_as_f64_loose_or_none")]
///     price: Option<f64>,
/// }
/// ```
pub fn deserialize_as_f64_loose_or_none<'de, D>(deserializer: D) -> Result<Option<f64>, D::Error>
where
    D: Deserializer<'de>,
{
    let data = Data::deserialize(deserializer)?;
    if let Some(v) = data.as_f64() {
        return Ok(Some(v));
    }
    let s = data.to_string();
    Ok(parsers::parse_f64_loose(&s))
}

/// Deserialize f64 as `Result<f64, String>`
///
/// Returns `Ok(value)` on success, `Err(original_string)` on failure.
///
/// # Examples
/// ```rust,ignore
/// use serde::Deserialize;
/// use serde_tabular::excel::deserializers::deserialize_as_f64_loose_or_string;
///
/// #[derive(Deserialize)]
/// struct Record {
///     #[serde(deserialize_with = "deserialize_as_f64_loose_or_string")]
///     price: Result<f64, String>,
/// }
/// ```
pub fn deserialize_as_f64_loose_or_string<'de, D>(
    deserializer: D,
) -> Result<Result<f64, String>, D::Error>
where
    D: Deserializer<'de>,
{
    Ok(match deserialize_as_f64_loose_or_none(deserializer)? {
        Some(v) => Ok(v),
        None => Err(String::new()),
    })
}

/// Deserialize i64 with loose parsing - returns `Option<i64>`
pub fn deserialize_as_i64_loose_or_none<'de, D>(deserializer: D) -> Result<Option<i64>, D::Error>
where
    D: Deserializer<'de>,
{
    let data = Data::deserialize(deserializer)?;
    if let Some(v) = data.as_i64() {
        return Ok(Some(v));
    }
    let s = data.to_string();
    Ok(parsers::parse_i64_loose(&s))
}

/// Deserialize i64 as `Result<i64, String>`
pub fn deserialize_as_i64_loose_or_string<'de, D>(
    deserializer: D,
) -> Result<Result<i64, String>, D::Error>
where
    D: Deserializer<'de>,
{
    let data = Data::deserialize(deserializer)?;
    if let Some(v) = data.as_i64() {
        return Ok(Ok(v));
    }
    let s = data.to_string();
    if let Some(v) = parsers::parse_i64_loose(&s) {
        Ok(Ok(v))
    } else {
        Ok(Err(s))
    }
}

/// Deserialize datetime - returns `Option<NaiveDateTime>`
///
/// First tries Excel's native datetime type (Excel serial dates),
/// then falls back to loose string parsing.
pub fn deserialize_as_datetime_loose_or_none<'de, D>(
    deserializer: D,
) -> Result<Option<NaiveDateTime>, D::Error>
where
    D: Deserializer<'de>,
{
    let data = Data::deserialize(deserializer)?;
    if let Some(dt) = data.as_datetime() {
        return Ok(Some(dt));
    }
    let s = data.to_string();
    Ok(parsers::parse_datetime_loose(&s))
}

/// Deserialize datetime as `Result<NaiveDateTime, String>`
pub fn deserialize_as_datetime_loose_or_string<'de, D>(
    deserializer: D,
) -> Result<Result<NaiveDateTime, String>, D::Error>
where
    D: Deserializer<'de>,
{
    let data = Data::deserialize(deserializer)?;
    if let Some(dt) = data.as_datetime() {
        return Ok(Ok(dt));
    }
    let s = data.to_string();
    if let Some(dt) = parsers::parse_datetime_loose(&s) {
        Ok(Ok(dt))
    } else {
        Ok(Err(s))
    }
}

/// Deserialize date - returns `Option<NaiveDate>`
pub fn deserialize_as_date_loose_or_none<'de, D>(
    deserializer: D,
) -> Result<Option<NaiveDate>, D::Error>
where
    D: Deserializer<'de>,
{
    let data = Data::deserialize(deserializer)?;
    if let Some(d) = data.as_date() {
        return Ok(Some(d));
    }
    let s = data.to_string();

    // Try RFC3339 -> extract date part
    if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(&s) {
        return Ok(Some(dt.naive_utc().date()));
    }
    Ok(parsers::parse_date_loose(&s))
}

/// Deserialize date as `Result<NaiveDate, String>`
pub fn deserialize_as_date_loose_or_string<'de, D>(
    deserializer: D,
) -> Result<Result<NaiveDate, String>, D::Error>
where
    D: Deserializer<'de>,
{
    Ok(match deserialize_as_date_loose_or_none(deserializer)? {
        Some(v) => Ok(v),
        None => Err(String::new()),
    })
}

/// Deserialize time - returns `Option<NaiveTime>`
pub fn deserialize_as_time_loose_or_none<'de, D>(
    deserializer: D,
) -> Result<Option<NaiveTime>, D::Error>
where
    D: Deserializer<'de>,
{
    let data = Data::deserialize(deserializer)?;
    if let Some(t) = data.as_time() {
        return Ok(Some(t));
    }
    let s = data.to_string();
    Ok(parsers::parse_time_loose(&s))
}

/// Deserialize time as `Result<NaiveTime, String>`
pub fn deserialize_as_time_loose_or_string<'de, D>(
    deserializer: D,
) -> Result<Result<NaiveTime, String>, D::Error>
where
    D: Deserializer<'de>,
{
    let data = Data::deserialize(deserializer)?;
    if let Some(t) = data.as_time() {
        return Ok(Ok(t));
    }
    let s = data.to_string();
    if let Some(t) = parsers::parse_time_loose(&s) {
        Ok(Ok(t))
    } else {
        Ok(Err(s))
    }
}

/// Deserialize duration - returns `Option<Duration>`
///
/// Uses calamine's DataType::as_duration which supports Excel serial values
/// and ISO 8601 Duration format (with chrono feature).
pub fn deserialize_as_duration_loose_or_none<'de, D>(
    deserializer: D,
) -> Result<Option<Duration>, D::Error>
where
    D: Deserializer<'de>,
{
    let data = Data::deserialize(deserializer)?;
    Ok(data.as_duration())
}

/// Deserialize duration as `Result<Duration, String>`
pub fn deserialize_as_duration_loose_or_string<'de, D>(
    deserializer: D,
) -> Result<Result<Duration, String>, D::Error>
where
    D: Deserializer<'de>,
{
    let data = Data::deserialize(deserializer)?;
    if let Some(dur) = data.as_duration() {
        return Ok(Ok(dur));
    }
    Ok(Err(data.to_string()))
}
