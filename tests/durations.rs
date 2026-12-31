use std::time::Duration;

use duration_text::{format, format_clock, parse, round_to, ParseError};

fn seconds(count: u64) -> Duration {
    Duration::from_secs(count)
}

#[test]
fn reads_numbers_with_units() {
    for (text, expected) in [
        ("45s", 45),
        ("90 min", 5_400),
        ("1h 30m", 5_400),
        ("1h30m", 5_400),
        (" 2 days ", 172_800),
        ("1w 1d", 691_200),
        ("0s", 0),
    ] {
        assert_eq!(parse(text), Ok(seconds(expected)), "{text}");
    }
}

#[test]
fn reads_milliseconds() {
    for (text, expected) in [
        ("1500ms", 1_500),
        ("1s 250ms", 1_250),
        ("1 millisecond", 1),
        ("20 milliseconds", 20),
    ] {
        assert_eq!(parse(text), Ok(Duration::from_millis(expected)), "{text}");
    }
}

#[test]
fn reads_a_clock_time() {
    assert_eq!(parse("1:30:00"), Ok(seconds(5_400)));
    assert_eq!(parse("100:00:01"), Ok(seconds(360_001)));
}

#[test]
fn says_why_a_text_is_no_duration() {
    for (text, expected) in [
        ("", ParseError::Empty),
        ("soon", ParseError::NoNumber("soon".into())),
        ("1h 5", ParseError::NoUnit("5".into())),
        ("3 moons", ParseError::UnknownUnit("moons".into())),
        ("1:99:00", ParseError::BadClock("1:99:00".into())),
        ("1:2:3", ParseError::BadClock("1:2:3".into())),
        ("1:00:00:00", ParseError::BadClock("1:00:00:00".into())),
    ] {
        assert_eq!(parse(text), Err(expected), "{text}");
    }
    assert_eq!(ParseError::NoUnit("5".into()).to_string(), "5 has no unit, such as h, m or s");
}

#[test]
fn writes_what_it_reads() {
    for text in ["1s", "1m 1s", "2h", "3d 4h 5m 6s"] {
        assert_eq!(parse(text).map(format), Ok(text.to_string()));
    }
}

#[test]
fn writes_a_clock_time() {
    assert_eq!(format_clock(seconds(0)), "0:00:00");
    assert_eq!(format_clock(seconds(90_000)), "25:00:00");
}

#[test]
fn rounds_to_a_step() {
    let quarter = seconds(900);
    assert_eq!(round_to(seconds(1_000), quarter), quarter);
    assert_eq!(round_to(seconds(1_350), quarter), seconds(1_800));
    assert_eq!(round_to(seconds(1_000), seconds(0)), seconds(1_000));
}
