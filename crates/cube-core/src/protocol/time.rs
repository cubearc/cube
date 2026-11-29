//! Exact Gregorian timestamps with an explicit source offset and Unix unit.
use super::{Result, invalid, limit, parameter};
use chrono::{DateTime, Datelike, NaiveDate, SecondsFormat, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Unit {
    Seconds,
    Milliseconds,
    Microseconds,
    Nanoseconds,
}

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct UnitOptions {
    pub unit: Unit,
}

impl Unit {
    fn scale(self) -> i128 {
        match self {
            Self::Seconds => 1_000_000_000,
            Self::Milliseconds => 1_000_000,
            Self::Microseconds => 1_000,
            Self::Nanoseconds => 1,
        }
    }
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Timestamp {
    pub original: Option<String>,
    pub offset: Option<String>,
    pub offset_minutes: Option<i16>,
    pub unix_seconds: Option<i64>,
    pub nanoseconds: u32,
    pub canonical: Option<String>,
}

fn digits(input: &[u8], offset: usize, length: usize) -> Result<u32> {
    let bytes = input
        .get(offset..offset + length)
        .ok_or_else(|| invalid(offset, "truncated timestamp field"))?;
    bytes
        .iter()
        .enumerate()
        .try_fold(0, |value, (index, byte)| {
            if !byte.is_ascii_digit() {
                return Err(invalid(offset + index, "invalid timestamp digit"));
            }
            Ok(value * 10 + u32::from(byte - b'0'))
        })
}

fn canonical(seconds: i64, nanos: u32) -> Option<String> {
    let instant = DateTime::<Utc>::from_timestamp(seconds, nanos)?;
    if !(1..=9999).contains(&instant.year()) {
        return None;
    }
    let raw = instant.to_rfc3339_opts(SecondsFormat::Nanos, true);
    let fixed = raw.strip_suffix('Z').expect("UTC formatter adds Z");
    let prefix = fixed.trim_end_matches('0').trim_end_matches('.');
    Some(format!("{prefix}Z"))
}

fn offset(raw: &[u8], start: usize) -> Result<Option<i16>> {
    match raw {
        b"Z" | b"z" => Ok(Some(0)),
        b"-00:00" => Ok(None),
        [sign @ (b'+' | b'-'), _, _, b':', _, _] => {
            let hours = digits(raw, 1, 2)?;
            let minutes = digits(raw, 4, 2)?;
            if hours > 23 || minutes > 59 {
                return Err(invalid(start, "invalid timestamp offset"));
            }
            let minutes = (hours * 60 + minutes) as i16;
            Ok(Some(if *sign == b'-' { -minutes } else { minutes }))
        }
        _ => Err(invalid(start, "timestamp requires Z or a numeric offset")),
    }
}

/// Parse a bounded RFC 3339 timestamp, keeping the special unknown local offset.
pub fn parse_rfc3339(input: &str) -> Result<Timestamp> {
    limit(input.len(), 128)?;
    let raw = input.as_bytes();
    if raw.len() < 20
        || raw[4] != b'-'
        || raw[7] != b'-'
        || !matches!(raw[10], b'T' | b't')
        || raw[13] != b':'
        || raw[16] != b':'
    {
        return Err(invalid(0, "invalid RFC 3339 timestamp layout"));
    }
    let year = digits(raw, 0, 4)? as i32;
    let month = digits(raw, 5, 2)?;
    let day = digits(raw, 8, 2)?;
    let hour = digits(raw, 11, 2)?;
    let minute = digits(raw, 14, 2)?;
    let second = digits(raw, 17, 2)?;
    let date = NaiveDate::from_ymd_opt(year, month, day)
        .filter(|_| year > 0)
        .ok_or_else(|| invalid(0, "invalid Gregorian date"))?;
    let mut end = 19;
    let mut nanos = 0;
    if raw[end] == b'.' {
        end += 1;
        let length = raw[end..]
            .iter()
            .take_while(|byte| byte.is_ascii_digit())
            .count();
        if !(1..=9).contains(&length) {
            return Err(invalid(end, "fraction requires one to nine digits"));
        }
        nanos = digits(raw, end, length)? * 10u32.pow((9 - length) as u32);
        end += length;
    }
    let offset_minutes = offset(&raw[end..], end)?;
    let wall = date
        .and_hms_nano_opt(hour, minute, second, nanos)
        .ok_or_else(|| invalid(11, "invalid clock time or unsupported leap second"))?;
    let unix_seconds =
        offset_minutes.map(|value| wall.and_utc().timestamp() - i64::from(value) * 60);
    Ok(Timestamp {
        original: Some(input.into()),
        offset: Some(input[end..].into()),
        offset_minutes,
        unix_seconds,
        nanoseconds: nanos,
        canonical: unix_seconds.and_then(|seconds| canonical(seconds, nanos)),
    })
}

/// Convert a signed Unix count into UTC using Euclidean subsecond division.
pub fn from_unix(value: i64, unit: Unit) -> Result<Timestamp> {
    let total = i128::from(value) * unit.scale();
    let seconds = i64::try_from(total.div_euclid(1_000_000_000))
        .map_err(|_| parameter("value", "Unix count outside representable range"))?;
    let nanos = total.rem_euclid(1_000_000_000) as u32;
    let text = canonical(seconds, nanos)
        .ok_or_else(|| parameter("value", "UTC year outside 0001 through 9999"))?;
    Ok(Timestamp {
        original: None,
        offset: None,
        offset_minutes: Some(0),
        unix_seconds: Some(seconds),
        nanoseconds: nanos,
        canonical: Some(text),
    })
}

/// Convert a known UTC instant into an exact signed Unix count.
pub fn to_unix(timestamp: &Timestamp, unit: Unit) -> Result<i64> {
    let seconds = timestamp
        .unix_seconds
        .ok_or_else(|| parameter("offset", "known UTC offset is required"))?;
    let total = i128::from(seconds) * 1_000_000_000 + i128::from(timestamp.nanoseconds);
    let scale = unit.scale();
    if total.rem_euclid(scale) != 0 {
        return Err(parameter(
            "unit",
            "Unix unit would discard fractional precision",
        ));
    }
    i64::try_from(total.div_euclid(scale))
        .map_err(|_| parameter("unit", "converted Unix count overflows i64"))
}
