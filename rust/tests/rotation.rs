use injection_site_rotator::{next_injection_site, LogEntry, RotationError, SiteRest};

const SITES: [&str; 4] = ["left abdomen", "right abdomen", "left thigh", "right thigh"];
const TODAY: &str = "2026-03-20";

fn order(sites: &[SiteRest]) -> Vec<(&str, Option<u32>)> {
    sites
        .iter()
        .map(|s| (s.site.as_str(), s.rested_days))
        .collect()
}

#[test]
fn starts_with_the_first_listed_site_when_the_log_is_empty() {
    let rotation = next_injection_site(&SITES, &[], TODAY).unwrap();
    assert_eq!(rotation.next, "left abdomen");
    assert_eq!(order(&rotation.sites), SITES.map(|s| (s, None)));
    assert_eq!(rotation.sites[0].last_used, None);
}

#[test]
fn puts_never_used_sites_ahead_of_rested_ones() {
    let log = [
        LogEntry::new("left abdomen", "2025-01-01"),
        LogEntry::new("right abdomen", "2026-03-13"),
        LogEntry::new("right thigh", "2026-03-06"),
    ];
    let rotation = next_injection_site(&SITES, &log, TODAY).unwrap();
    assert_eq!(rotation.next, "left thigh");
}

#[test]
fn ranks_by_rest() {
    let log = [
        LogEntry::new("right thigh", "2026-03-18"),
        LogEntry::new("left abdomen", "2026-02-25"),
        LogEntry::new("left thigh", "2026-03-11"),
        LogEntry::new("right abdomen", "2026-03-04"),
    ];
    let rotation = next_injection_site(&SITES, &log, TODAY).unwrap();
    assert_eq!(
        order(&rotation.sites),
        [
            ("left abdomen", Some(23)),
            ("right abdomen", Some(16)),
            ("left thigh", Some(9)),
            ("right thigh", Some(2)),
        ]
    );
}

#[test]
fn uses_the_latest_entry_whatever_the_log_order() {
    let log = [
        LogEntry::new("a", "2026-03-19"),
        LogEntry::new("a", "2026-01-01"),
        LogEntry::new("b", "2026-03-10"),
    ];
    let rotation = next_injection_site(&["a", "b"], &log, TODAY).unwrap();
    assert_eq!(rotation.next, "b");
    assert_eq!(rotation.sites[1].last_used.as_deref(), Some("2026-03-19"));
    assert_eq!(rotation.sites[1].rested_days, Some(1));
}

#[test]
fn breaks_ties_by_the_site_list() {
    let log = [
        LogEntry::new("b", "2026-03-10"),
        LogEntry::new("a", "2026-03-10"),
    ];
    let next = |sites: &[&str]| next_injection_site(sites, &log, TODAY).unwrap().next;
    assert_eq!(next(&["a", "b"]), "a");
    assert_eq!(next(&["b", "a"]), "b");
}

#[test]
fn matches_names_loosely_and_reports_unknown_ones_once() {
    let log = [
        LogEntry::new(" Left Abdomen ", TODAY),
        LogEntry::new("left arm", "2026-03-01"),
        LogEntry::new("Left Arm", "2026-03-02"),
    ];
    let rotation = next_injection_site(&SITES, &log, TODAY).unwrap();
    assert_eq!(rotation.next, "right abdomen");
    let last = rotation.sites.last().unwrap();
    assert_eq!(
        (last.site.as_str(), last.rested_days),
        ("left abdomen", Some(0))
    );
    assert_eq!(rotation.ignored_sites, ["left arm"]);
}

#[test]
fn counts_calendar_days_across_leap_days_and_years() {
    let rested = |from, to| {
        next_injection_site(&["a"], &[LogEntry::new("a", from)], to)
            .unwrap()
            .sites[0]
            .rested_days
    };
    assert_eq!(rested("2028-02-28", "2028-03-01"), Some(2));
    assert_eq!(rested("2100-02-28", "2100-03-01"), Some(1));
    assert_eq!(rested("2025-12-31", "2026-01-01"), Some(1));
    assert_eq!(rested("0000-01-01", "0001-01-01"), Some(366));
    assert_eq!(rested("0000-01-01", "9999-12-31"), Some(3_652_424));
}

#[test]
fn accepts_owned_site_names() {
    let sites: Vec<String> = vec!["a".into(), "b".into()];
    assert_eq!(next_injection_site(&sites, &[], TODAY).unwrap().next, "a");
}

#[test]
fn rejects_bad_sites() {
    let err = |sites: &[&str]| next_injection_site(sites, &[], TODAY).unwrap_err();
    assert_eq!(err(&[]), RotationError::NoSites);
    assert_eq!(err(&["a", " "]), RotationError::BlankSite);
    assert_eq!(err(&["a", "A "]), RotationError::DuplicateSite("A".into()));
}

#[test]
fn rejects_bad_log_entries() {
    let err =
        |site, date| next_injection_site(&["a"], &[LogEntry::new(site, date)], TODAY).unwrap_err();
    assert_eq!(
        err("", "2026-03-01"),
        RotationError::BlankLogSite { index: 0 }
    );
    assert_eq!(
        err("a", "2026-03-21"),
        RotationError::FutureLogDate {
            index: 0,
            date: "2026-03-21".into()
        }
    );
    for date in [
        "03/01/2026",
        "2026-02-30",
        "2026-02-29",
        "2026-13-01",
        "2026-00-10",
        "2026-01-00",
        "2026-1-5",
        "+026-01-05",
        "",
    ] {
        assert_eq!(
            err("a", date),
            RotationError::InvalidLogDate {
                index: 0,
                date: date.into()
            }
        );
    }
}

#[test]
fn rejects_an_invalid_today() {
    let err = next_injection_site(&["a"], &[], "tomorrow").unwrap_err();
    assert_eq!(err, RotationError::InvalidToday("tomorrow".into()));
    assert!(err.to_string().contains("today"));
}

/// Replays results recorded from the npm library (see fixtures/generate.mjs).
#[test]
fn agrees_with_the_npm_library() {
    let list = |field: &'static str| field.split('|').filter(|s| !s.is_empty());
    let mut cases = 0;
    for line in include_str!("fixtures/rotations.tsv").lines() {
        let fields: Vec<&'static str> = line.split('\t').collect();
        let [today, sites, log, next, ranked, ignored] = fields[..] else {
            panic!("bad fixture line: {line}");
        };
        let sites: Vec<&str> = list(sites).collect();
        let log: Vec<LogEntry> = list(log)
            .map(|e| {
                let (site, date) = e.split_once('@').unwrap();
                LogEntry::new(site, date)
            })
            .collect();

        let rotation = next_injection_site(&sites, &log, today).unwrap();
        let got: Vec<String> = rotation
            .sites
            .iter()
            .map(|s| {
                let days = s.rested_days.map_or("-".to_string(), |d| d.to_string());
                format!(
                    "{}@{}@{days}",
                    s.site,
                    s.last_used.as_deref().unwrap_or("-")
                )
            })
            .collect();
        assert_eq!(rotation.next, next, "{line}");
        assert_eq!(got.join("|"), ranked, "{line}");
        assert_eq!(rotation.ignored_sites.join("|"), ignored, "{line}");
        cases += 1;
    }
    assert_eq!(cases, 300);
}
