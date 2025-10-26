use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use serde::{Deserialize, Deserializer};
use crate::parsers::{
    parse_date_loose, parse_datetime_loose, parse_f64_loose, parse_time_loose,
};

/// f64：能解析则 Ok(v)，否则保留原字符串 Err(s)
pub fn deserialize_as_f64_loose_or_string<'de, D>(
    deserializer: D,
) -> Result<Result<f64, String>, D::Error>
where
    D: Deserializer<'de>,
{
    let s = String::deserialize(deserializer)?;
    Ok(match parse_f64_loose(&s) {
        Some(v) => Ok(v),
        None => Err(s),
    })
}

/// DateTime：能解析则 Ok(dt)，否则 Err(s)
pub fn deserialize_as_datetime_loose_or_string<'de, D>(
    deserializer: D,
) -> Result<Result<NaiveDateTime, String>, D::Error>
where
    D: Deserializer<'de>,
{
    let s = String::deserialize(deserializer)?;
    Ok(match parse_datetime_loose(&s) {
        Some(dt) => Ok(dt),
        None => Err(s),
    })
}

/// Date：能解析则 Some(date)，空/无效返回 None
pub fn deserialize_as_date_loose_or_none<'de, D>(
    deserializer: D,
) -> Result<Option<NaiveDate>, D::Error>
where
    D: Deserializer<'de>,
{
    let s = String::deserialize(deserializer)?;
    if s.trim().is_empty() {
        return Ok(None);
    }
    Ok(parse_date_loose(&s))
}

/// Time：能解析则 Ok(t)，否则 Err(s)
pub fn deserialize_as_time_loose_or_string<'de, D>(
    deserializer: D,
) -> Result<Result<NaiveTime, String>, D::Error>
where
    D: Deserializer<'de>,
{
    let s = String::deserialize(deserializer)?;
    Ok(match parse_time_loose(&s) {
        Some(t) => Ok(t),
        None => Err(s),
    })
}

