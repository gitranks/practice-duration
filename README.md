# practice-duration

**This is a practice project of [GitRanks](https://gitranks.com). It is used to try GitRanks Contribute, and its
issues are real but small.** Most pull requests are closed after two days so that the next person can work on the same
issue.

Reads durations as people write them, and writes them back in a short form. A library, and a command to try it.

```
$ cargo run --quiet -- 1h 30m
1h 30m
1:30:00
5400 seconds
```

## Use

It needs Rust 1.74 or newer and has no dependencies. It is not on crates.io: clone it, or name the repository as a git
dependency.

```rust
use duration_text::{format, format_clock, parse, round_to};
use std::time::Duration;

let break_time = parse("1h 40m").unwrap();
assert_eq!(break_time, Duration::from_secs(6_000));
assert_eq!(format(break_time), "1h 40m");
assert_eq!(format_clock(break_time), "1:40:00");
assert_eq!(round_to(break_time, Duration::from_secs(900)), Duration::from_secs(6_300));
```

`parse` takes numbers with units, with or without spaces, and a clock time written as `h:mm:ss`:

| Unit | Names |
| --- | --- |
| Milliseconds | `ms`, `millisecond`, `milliseconds` |
| Seconds | `s`, `sec`, `second`, `seconds` |
| Minutes | `m`, `min`, `minute`, `minutes` |
| Hours | `h`, `hour`, `hours` |
| Days | `d`, `day`, `days` |
| Weeks | `w`, `week`, `weeks` |

A text that is no duration gives a `ParseError` that says why. The command ends with exit code 2 then.

## Work on it

`cargo test` runs the tests. See [CONTRIBUTING.md](CONTRIBUTING.md) before you open a pull request.

## License

MIT
