# injection-site-rotator

A small Rust crate that keeps an injection site rotation in order. Hand it your list of sites, the dates you used them and today's date; it hands back the list sorted so that the site due next is on top.

It has one function, uses only the standard library, and does no I/O.

> **Not medical advice.** All this code does is compare dates. Your clinician is the person to ask about which sites to use and how much rest they need.

## Add it

```sh
cargo add injection-site-rotator
```

## Example

```rust
use injection_site_rotator::{next_injection_site, LogEntry, RotationError};

fn main() -> Result<(), RotationError> {
    let sites = ["right abdomen", "left abdomen", "right thigh", "left thigh"];
    let log = [
        LogEntry::new("right abdomen", "2026-06-01"),
        LogEntry::new("left abdomen", "2026-06-08"),
        LogEntry::new("right thigh", "2026-06-15"),
    ];

    let rotation = next_injection_site(&sites, &log, "2026-06-22")?;

    // The left thigh is not in the log yet, so it goes first.
    assert_eq!(rotation.next, "left thigh");

    for entry in &rotation.sites {
        match entry.rested_days {
            Some(days) => println!("{}: {days} days", entry.site),
            None => println!("{}: not used yet", entry.site),
        }
    }
    Ok(())
}
```

That prints:

```text
left thigh: not used yet
right abdomen: 21 days
left abdomen: 14 days
right thigh: 7 days
```

## Rules

- Unused sites lead, followed by used ones from most to fewest days of rest. Your own list order settles any tie.
- Only a site's newest log entry matters, and entries can arrive unsorted.
- `"Left Thigh "` and `"left thigh"` are the same site. A logged name that is not on your list does not affect the ranking; look for it in `ignored_sites`.
- Dates are `YYYY-MM-DD` strings. Days that do not exist, log entries later than today, and blank or repeated sites come back as a `RotationError`.

## Compared with the TypeScript package

The TypeScript package, [injection-site-rotator on npm](https://www.npmjs.com/package/injection-site-rotator), follows the same rules, and the tests here replay cases recorded from it. One thing differs: Rust's standard library cannot tell the local date, so `today` is a required argument here. The MCP server is only in the TypeScript package.

## About

This crate comes from the makers of [Kincurve](https://kincurve.com/). It is available under the MIT license.
