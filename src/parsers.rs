//! Core parsing functions that work with plain strings (format-agnostic)
//!
//! These parsers handle:
//! - Currency symbols ($ € £ ¥ etc.)
//! - Thousand separators (comma, dot, space, NBSP)
//! - Parentheses for negatives: "(1,234.56)" → -1234.56
//! - Percentages: "12.5%" → 0.125
//! - European formats: "1.234,56" → 1234.56
//! - Various date/time formats

use chrono::{NaiveDate, NaiveDateTime, NaiveTime};

/// Parse f64 with loose rules supporting currency, thousand separators, percentages, etc.
///
/// # Examples
/// ```
/// use serde_tabular::parsers::parse_f64_loose;
///
/// assert_eq!(parse_f64_loose("$1,234.56"), Some(1234.56));
/// assert_eq!(parse_f64_loose("€1.234,56"), Some(1234.56));
/// assert_eq!(parse_f64_loose("(100)"), Some(-100.0));
/// assert_eq!(parse_f64_loose("12.5%"), Some(0.125));
/// ```
pub fn parse_f64_loose(input: &str) -> Option<f64> {
    let mut s = input.trim();
    if s.is_empty() {
        return None;
    }

    // Handle parentheses for negative numbers
    let mut neg = false;
    if s.starts_with('(') && s.ends_with(')') {
        neg = true;
        s = &s[1..s.len() - 1];
        s = s.trim();
    }

    // Remove currency symbols
    s = s.trim_matches(|c: char| {
        matches!(
            c,
            '$' | '€' | '£' | '¥' | '₩' | '₹' | '₽' | '₺' | '₫' | '₦' | '₪' | '₴' | '₱'
        )
    });

    // Handle percentages
    let is_percent = s.ends_with('%');
    if is_percent {
        s = s.trim_end_matches('%').trim();
    }

    // Remove whitespace and NBSP
    let s = s.replace([' ', '\u{00A0}'], "");

    // Keep only digits, decimal separators, and minus sign
    let mut buf = String::new();
    for ch in s.chars() {
        if ch.is_ascii_digit() || ch == '.' || ch == ',' || ch == '-' {
            buf.push(ch);
        }
    }

    // Determine decimal separator (last . or ,)
    let last_dot = buf.rfind('.');
    let last_comma = buf.rfind(',');
    let decimal_sep = match (last_dot, last_comma) {
        (Some(d), Some(c)) => if d > c { '.' } else { ',' },
        (Some(_), None) => '.',
        (None, Some(_)) => ',',
        (None, None) => '.',
    };

    // Normalize
    let mut norm = String::new();
    for ch in buf.chars() {
        match ch {
            '.' | ',' => {
                if ch == decimal_sep {
                    norm.push('.');
                }
                // Otherwise treat as thousand separator (discard)
            }
            _ => norm.push(ch),
        }
    }

    if norm.is_empty() || norm == "-" {
        return None;
    }

    if let Ok(mut v) = norm.parse::<f64>() {
        if neg {
            v = -v;
        }
        if is_percent {
            v /= 100.0;
        }
        return Some(v);
    }
    None
}

/// Parse i64 with loose rules (uses `parse_f64_loose` and truncates)
///
/// # Examples
/// ```
/// use serde_tabular::parsers::parse_i64_loose;
///
/// assert_eq!(parse_i64_loose("1,234"), Some(1234));
/// assert_eq!(parse_i64_loose("(100)"), Some(-100));
/// ```
pub fn parse_i64_loose(input: &str) -> Option<i64> {
    parse_f64_loose(input).map(|v| v.trunc() as i64)
}

/// Parse datetime with multiple format support (RFC3339, ISO 8601, common local formats)
///
/// # Examples
/// ```
/// use serde_tabular::parsers::parse_datetime_loose;
///
/// assert!(parse_datetime_loose("2024-01-15T14:30:00").is_some());
/// assert!(parse_datetime_loose("2024-01-15 14:30:00").is_some());
/// assert!(parse_datetime_loose("01/15/2024 14:30").is_some());
/// ```
pub fn parse_datetime_loose(s: &str) -> Option<NaiveDateTime> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }

    // Try RFC3339 (with timezone)
    if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(s) {
        return Some(dt.naive_utc());
    }

    // Try various datetime formats
    let fmts = [
        "%Y-%m-%dT%H:%M:%S%.f",
        "%Y-%m-%dT%H:%M:%S",
        "%Y-%m-%dT%H:%M",
        "%Y-%m-%d %H:%M:%S%.f",
        "%Y-%m-%d %H:%M:%S",
        "%Y-%m-%d %H:%M",
        "%Y%m%dT%H%M%S%.f",
        "%Y%m%dT%H%M%S",
        "%Y%m%dT%H%M",
        "%Y/%m/%d %H:%M:%S%.f",
        "%Y/%m/%d %H:%M:%S",
        "%Y/%m/%d %H:%M",
        "%m/%d/%Y %H:%M:%S%.f",
        "%m/%d/%Y %H:%M:%S",
        "%m/%d/%Y %H:%M",
        "%d/%m/%Y %H:%M:%S%.f",
        "%d/%m/%Y %H:%M:%S",
        "%d/%m/%Y %H:%M",
    ];
    for f in &fmts {
        if let Ok(dt) = NaiveDateTime::parse_from_str(s, f) {
            return Some(dt);
        }
    }

    // Try date-only formats (add 00:00:00)
    let date_only = [
        "%Y-%m-%d", "%Y/%m/%d", "%m/%d/%Y", "%d/%m/%Y", "%Y.%m.%d", "%Y%m%d",
    ];
    for f in &date_only {
        if let Ok(d) = NaiveDate::parse_from_str(s, f) {
            return d.and_hms_opt(0, 0, 0);
        }
    }
    None
}

/// Parse date with multiple format support
///
/// # Examples
/// ```
/// use serde_tabular::parsers::parse_date_loose;
///
/// assert!(parse_date_loose("2024-01-15").is_some());
/// assert!(parse_date_loose("01/15/2024").is_some());
/// assert!(parse_date_loose("15/01/2024").is_some());
/// ```
pub fn parse_date_loose(s: &str) -> Option<NaiveDate> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }

    // Try RFC3339 (extract date part)
    if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(s) {
        return Some(dt.naive_utc().date());
    }

    // Try common date formats
    let fmts = [
        "%Y-%m-%d", "%Y/%m/%d", "%d/%m/%Y", "%m/%d/%Y", "%Y.%m.%d", "%Y%m%d",
    ];
    for f in &fmts {
        if let Ok(d) = NaiveDate::parse_from_str(s, f) {
            return Some(d);
        }
    }
    None
}

/// Parse time with multiple format support (24h and 12h with AM/PM)
///
/// # Examples
/// ```
/// use serde_tabular::parsers::parse_time_loose;
///
/// assert!(parse_time_loose("14:30:00").is_some());
/// assert!(parse_time_loose("2:30 PM").is_some());
/// assert!(parse_time_loose("14:30").is_some());
/// ```
pub fn parse_time_loose(s: &str) -> Option<NaiveTime> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }

    let fmts = [
        "%H:%M:%S%.f",
        "%H:%M:%S",
        "%H:%M",
        "%I:%M:%S%.f %p",
        "%I:%M %p",
    ];
    for f in &fmts {
        if let Ok(t) = NaiveTime::parse_from_str(s, f) {
            return Some(t);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_f64_loose() {
        assert_eq!(parse_f64_loose("$1,234.56"), Some(1234.56));
        assert_eq!(parse_f64_loose("€1.234,56"), Some(1234.56));
        assert_eq!(parse_f64_loose("(100)"), Some(-100.0));
        assert_eq!(parse_f64_loose("12.5%"), Some(0.125));
        assert_eq!(parse_f64_loose("¥1,000"), Some(1000.0));
        assert_eq!(parse_f64_loose(""), None);
    }

    #[test]
    fn test_parse_i64_loose() {
        assert_eq!(parse_i64_loose("1,234"), Some(1234));
        assert_eq!(parse_i64_loose("(100)"), Some(-100));
        assert_eq!(parse_i64_loose("$1,234.99"), Some(1234));
    }

    #[test]
    fn test_parse_datetime_loose() {
        assert!(parse_datetime_loose("2024-01-15T14:30:00").is_some());
        assert!(parse_datetime_loose("2024-01-15 14:30:00").is_some());
        assert!(parse_datetime_loose("01/15/2024 14:30").is_some());
        assert!(parse_datetime_loose("").is_none());
    }

    #[test]
    fn test_parse_date_loose() {
        assert!(parse_date_loose("2024-01-15").is_some());
        assert!(parse_date_loose("01/15/2024").is_some());
        assert!(parse_date_loose("").is_none());
    }

    #[test]
    fn test_parse_time_loose() {
        assert!(parse_time_loose("14:30:00").is_some());
        assert!(parse_time_loose("2:30 PM").is_some());
        assert!(parse_time_loose("14:30").is_some());
        assert!(parse_time_loose("").is_none());
    }
}

