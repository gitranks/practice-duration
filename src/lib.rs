//! Reads and writes durations as people write them: `1h 30m`, `90 min`, `1:30:00`.
//!
//! ```
//! use duration_text::{format, parse};
//! use std::time::Duration;
//!
//! assert_eq!(parse("1h 30m"), Ok(Duration::from_secs(5400)));
//! assert_eq!(format(Duration::from_secs(5400)), "1h 30m");
//! ```

mod format;
mod parse;

pub use format::{format, format_clock, round_to};
pub use parse::{parse, ParseError};
