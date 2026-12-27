use std::time::Duration;

const UNITS: [(&str, u64); 4] = [("d", 86_400), ("h", 3_600), ("m", 60), ("s", 1)];

/// Writes a duration with units, the largest first, and leaves out the ones that are zero. Parts of a second are left
/// out.
///
/// ```
/// use duration_text::format;
/// use std::time::Duration;
///
/// assert_eq!(format(Duration::from_secs(90_061)), "1d 1h 1m 1s");
/// assert_eq!(format(Duration::from_secs(7_200)), "2h");
/// ```
pub fn format(duration: Duration) -> String {
    let mut left = duration.as_secs();
    let mut parts = Vec::new();
    for (unit, size) in UNITS {
        let count = left / size;
        left %= size;
        if count > 0 {
            parts.push(format!("{count}{unit}"));
        }
    }
    parts.join(" ")
}

/// Writes a duration as a clock does, `h:mm:ss`. A day is 24 hours more.
///
/// ```
/// use duration_text::format_clock;
/// use std::time::Duration;
///
/// assert_eq!(format_clock(Duration::from_secs(5_405)), "1:30:05");
/// ```
pub fn format_clock(duration: Duration) -> String {
    let seconds = duration.as_secs();
    format!("{}:{:02}:{:02}", seconds / 3600, seconds / 60 % 60, seconds % 60)
}

/// Rounds to the closest multiple of `step`, up when it is exactly between two. A `step` below one second changes
/// nothing.
pub fn round_to(duration: Duration, step: Duration) -> Duration {
    let step = step.as_secs();
    if step == 0 {
        return duration;
    }
    let seconds = duration.as_secs();
    Duration::from_secs((seconds + step / 2) / step * step)
}
