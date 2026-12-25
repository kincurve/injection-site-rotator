//! Rank a list of injection sites by how long each has rested.
//!
//! You supply the sites you rotate through, a log of past uses and today's
//! date. [`next_injection_site`] returns every site in rotation order: sites
//! that were never used, then the one with the most days since its last use.
//! Equal sites keep the order of your list, so the result is deterministic.
//!
//! This crate only sorts names by date. It is **not medical advice**: ask your
//! clinician which sites suit you and how long they should rest.
//!
//! ```
//! use injection_site_rotator::{next_injection_site, LogEntry};
//!
//! let log = [
//!     LogEntry::new("left thigh", "2026-05-02"),
//!     LogEntry::new("right thigh", "2026-05-09"),
//! ];
//! let rotation = next_injection_site(&["left thigh", "right thigh"], &log, "2026-05-16")?;
//!
//! assert_eq!(rotation.next, "left thigh");
//! assert_eq!(rotation.sites[0].rested_days, Some(14));
//! # Ok::<(), injection_site_rotator::RotationError>(())
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::cmp::Reverse;
use std::fmt;

/// One past use of a site.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LogEntry<'a> {
    /// Body site, matched to the site list ignoring case and surrounding spaces.
    pub site: &'a str,
    /// Calendar date, `YYYY-MM-DD`.
    pub date: &'a str,
}

impl<'a> LogEntry<'a> {
    /// Creates an entry. The values are checked by [`next_injection_site`].
    pub const fn new(site: &'a str, date: &'a str) -> Self {
        Self { site, date }
    }
}

/// How long one site has rested.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SiteRest {
    /// Site name as given in the site list, without surrounding spaces.
    pub site: String,
    /// Most recent date in the log, or `None` if the site was never used.
    pub last_used: Option<String>,
    /// Whole days since `last_used`, or `None` if the site was never used.
    pub rested_days: Option<u32>,
}

/// The answer from [`next_injection_site`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Rotation {
    /// The site to use next. Always the first entry of `sites`.
    pub next: String,
    /// Every site in rotation order: never used first, then longest rested.
    pub sites: Vec<SiteRest>,
    /// Names found in the log but not in the site list (typos, retired sites).
    pub ignored_sites: Vec<String>,
}

/// Why the input was rejected.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RotationError {
    /// The site list is empty.
    NoSites,
    /// A site in the list is empty or only spaces.
    BlankSite,
    /// The same site is listed twice, ignoring case and surrounding spaces.
    DuplicateSite(String),
    /// `today` is not a real date in `YYYY-MM-DD` form.
    InvalidToday(String),
    /// A log entry has an empty site name.
    BlankLogSite {
        /// Position in the log, from 0.
        index: usize,
    },
    /// A log entry's date is not a real date in `YYYY-MM-DD` form.
    InvalidLogDate {
        /// Position in the log, from 0.
        index: usize,
        /// The rejected value.
        date: String,
    },
    /// A log entry is dated after `today`.
    FutureLogDate {
        /// Position in the log, from 0.
        index: usize,
        /// The entry's date.
        date: String,
    },
}

impl fmt::Display for RotationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSites => write!(f, "the site list is empty"),
            Self::BlankSite => write!(f, "a site in the list has no name"),
            Self::DuplicateSite(site) => write!(f, "site listed twice: {site:?}"),
            Self::InvalidToday(date) => {
                write!(f, "today must be a real YYYY-MM-DD date, got {date:?}")
            }
            Self::BlankLogSite { index } => write!(f, "log entry {index} has no site name"),
            Self::InvalidLogDate { index, date } => write!(
                f,
                "log entry {index} needs a real YYYY-MM-DD date, got {date:?}"
            ),
            Self::FutureLogDate { index, date } => {
                write!(f, "log entry {index} is dated after today: {date}")
            }
        }
    }
}

impl std::error::Error for RotationError {}

/// Ranks `sites` for the day `today` (`YYYY-MM-DD`).
///
/// Never-used sites come first, then the longest rested. Ties go to whichever
/// site is earlier in `sites`. The log may be in any order; only the latest
/// entry of each site counts.
///
/// # Errors
///
/// Returns a [`RotationError`] if the site list is empty, has a blank or
/// repeated name, or if a date is malformed, impossible or later than `today`.
///
/// # Examples
///
/// ```
/// use injection_site_rotator::{next_injection_site, LogEntry};
///
/// let log = [LogEntry::new("Left Arm ", "2026-05-02"), LogEntry::new("hip", "2026-05-03")];
/// let rotation = next_injection_site(&["left arm", "right arm"], &log, "2026-05-16")?;
///
/// assert_eq!(rotation.next, "right arm"); // never used
/// assert_eq!(rotation.sites[1].last_used.as_deref(), Some("2026-05-02"));
/// assert_eq!(rotation.ignored_sites, ["hip"]);
/// # Ok::<(), injection_site_rotator::RotationError>(())
/// ```
pub fn next_injection_site<S: AsRef<str>>(
    sites: &[S],
    log: &[LogEntry<'_>],
    today: &str,
) -> Result<Rotation, RotationError> {
    if sites.is_empty() {
        return Err(RotationError::NoSites);
    }

    let mut keys: Vec<String> = Vec::with_capacity(sites.len());
    let mut ranked: Vec<SiteRest> = Vec::with_capacity(sites.len());
    for site in sites {
        let name = site.as_ref().trim();
        if name.is_empty() {
            return Err(RotationError::BlankSite);
        }
        let key = name.to_lowercase();
        if keys.contains(&key) {
            return Err(RotationError::DuplicateSite(name.to_string()));
        }
        keys.push(key);
        ranked.push(SiteRest {
            site: name.to_string(),
            last_used: None,
            rested_days: None,
        });
    }

    let today_number =
        day_number(today).ok_or_else(|| RotationError::InvalidToday(today.to_string()))?;
    let mut ignored_sites: Vec<String> = Vec::new();

    for (index, entry) in log.iter().enumerate() {
        let name = entry.site.trim();
        if name.is_empty() {
            return Err(RotationError::BlankLogSite { index });
        }
        let date = entry.date.to_string();
        let Some(used) = day_number(entry.date) else {
            return Err(RotationError::InvalidLogDate { index, date });
        };
        if used > today_number {
            return Err(RotationError::FutureLogDate { index, date });
        }
        let rested = today_number - used;

        let key = name.to_lowercase();
        if let Some(i) = keys.iter().position(|k| *k == key) {
            if ranked[i].rested_days.map_or(true, |days| rested < days) {
                ranked[i].last_used = Some(date);
                ranked[i].rested_days = Some(rested);
            }
        } else if !ignored_sites.iter().any(|s| s.to_lowercase() == key) {
            ignored_sites.push(name.to_string());
        }
    }

    // The sort is stable, so ties keep the order of `sites`.
    ranked.sort_by_key(|s| (s.rested_days.is_some(), Reverse(s.rested_days)));

    Ok(Rotation {
        next: ranked[0].site.clone(),
        sites: ranked,
        ignored_sites,
    })
}

/// Days since 0000-01-01, or `None` if `date` is not a real `YYYY-MM-DD` date.
fn day_number(date: &str) -> Option<u32> {
    let bytes = date.as_bytes();
    let well_formed = bytes.len() == 10
        && bytes.iter().enumerate().all(|(i, b)| match i {
            4 | 7 => *b == b'-',
            _ => b.is_ascii_digit(),
        });
    if !well_formed {
        return None;
    }
    let year: u32 = date[..4].parse().ok()?;
    let month: usize = date[5..7].parse().ok()?;
    let day: u32 = date[8..].parse().ok()?;

    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let february = if leap { 29 } else { 28 };
    let lengths = [31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    if !(1..=12).contains(&month) || day < 1 || day > lengths[month - 1] {
        return None;
    }

    // Leap days in the years before this one; year 0 is a leap year.
    let leap_days = match year.checked_sub(1) {
        Some(y) => y / 4 - y / 100 + y / 400 + 1,
        None => 0,
    };
    Some(year * 365 + leap_days + lengths[..month - 1].iter().sum::<u32>() + day - 1)
}

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;
