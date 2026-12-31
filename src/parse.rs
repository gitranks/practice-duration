use std::fmt;
use std::time::Duration;

/// Why a text is no duration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    /// There is nothing in the text.
    Empty,
    /// A number was expected here.
    NoNumber(String),
    /// A number with no unit behind it, such as the `5` in `1h 5`.
    NoUnit(String),
    /// A unit that is not known.
    UnknownUnit(String),
    /// A clock time that is not written as `h:mm:ss`.
    BadClock(String),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Empty => write!(f, "there is no duration in an empty text"),
            ParseError::NoNumber(rest) => write!(f, "a number was expected at \"{rest}\""),
            ParseError::NoUnit(number) => write!(f, "{number} has no unit, such as h, m or s"),
            ParseError::UnknownUnit(unit) => write!(f, "\"{unit}\" is not a unit of time"),
            ParseError::BadClock(text) => write!(f, "\"{text}\" is not a time such as 1:30:00"),
        }
    }
}

impl std::error::Error for ParseError {}

/// The milliseconds in a unit, by any of its names.
fn millis_in(unit: &str) -> Option<u64> {
    match unit {
        "ms" | "millisecond" | "milliseconds" => Some(1),
        "s" | "sec" | "second" | "seconds" => Some(1000),
        "m" | "min" | "minute" | "minutes" => Some(60 * 1000),
        "h" | "hour" | "hours" => Some(60 * 60 * 1000),
        "d" | "day" | "days" => Some(24 * 60 * 60 * 1000),
        "w" | "week" | "weeks" => Some(7 * 24 * 60 * 60 * 1000),
        _ => None,
    }
}

/// Reads a duration: numbers with units (`1h 30m`, `2 days`), or a clock time (`1:30:00`).
///
/// ```
/// use duration_text::parse;
/// use std::time::Duration;
///
/// assert_eq!(parse("2 days"), Ok(Duration::from_secs(172_800)));
/// assert_eq!(parse("0:01:05"), Ok(Duration::from_secs(65)));
/// assert!(parse("soon").is_err());
/// ```
pub fn parse(text: &str) -> Result<Duration, ParseError> {
    let text = text.trim();
    if text.is_empty() {
        return Err(ParseError::Empty);
    }
    if text.contains(':') {
        return parse_clock(text);
    }

    let mut rest = text;
    let mut millis = 0;
    while !rest.is_empty() {
        let (number, after) = split_where(rest, |c| !c.is_ascii_digit());
        if number.is_empty() {
            return Err(ParseError::NoNumber(rest.to_string()));
        }
        let (unit, after) = split_where(after.trim_start(), |c| !c.is_alphabetic());
        if unit.is_empty() {
            return Err(ParseError::NoUnit(number.to_string()));
        }
        let size = millis_in(unit).ok_or_else(|| ParseError::UnknownUnit(unit.to_string()))?;
        millis += number.parse::<u64>().unwrap() * size;
        rest = after.trim_start();
    }
    Ok(Duration::from_millis(millis))
}

/// The text up to the first character that `ends` it, and the rest.
fn split_where(text: &str, ends: impl Fn(char) -> bool) -> (&str, &str) {
    text.split_at(text.find(ends).unwrap_or(text.len()))
}

/// Reads `h:mm:ss`: any count of hours, then minutes and seconds in two digits below 60.
fn parse_clock(text: &str) -> Result<Duration, ParseError> {
    let bad = || ParseError::BadClock(text.to_string());
    let parts: Vec<&str> = text.split(':').collect();
    let [hours, minutes, seconds] = parts[..] else {
        return Err(bad());
    };
    let below_60 = |part: &str| match part.parse::<u64>() {
        Ok(value) if part.len() == 2 && value < 60 => Ok(value),
        _ => Err(bad()),
    };
    let hours: u32 = hours.parse().map_err(|_| bad())?;
    Ok(Duration::from_secs(
        u64::from(hours) * 3600 + below_60(minutes)? * 60 + below_60(seconds)?,
    ))
}
