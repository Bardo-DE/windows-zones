//! Windows time zone names to IANA time zone names.
//!
//! Outlook, Exchange, Microsoft Graph and the Windows registry name time zones their own way:
//! `Pacific Standard Time`, `W. Europe Standard Time`, `Tokyo Standard Time`. Everything else —
//! the IANA tz database, and the libraries built on it such as `jiff`, `chrono-tz` and `time-tz` —
//! knows `America/Los_Angeles`, `Europe/Berlin` and `Asia/Tokyo`. This crate is the table between
//! the two, taken from the Unicode CLDR, and a lookup.
//!
//! ```
//! assert_eq!(windows_zones::iana("Pacific Standard Time"), Some("America/Los_Angeles"));
//! assert_eq!(windows_zones::iana("W. Europe Standard Time"), Some("Europe/Berlin"));
//! assert_eq!(windows_zones::iana("Europe/Paris"), None);
//! ```
//!
//! # Where Windows names turn up
//!
//! - An iCalendar invitation from Outlook or Exchange: `DTSTART;TZID=W. Europe Standard Time:...`,
//!   often with a `VTIMEZONE` that only gives rules, not an IANA name.
//! - Microsoft Graph's calendar API: an event's `start.timeZone`, and the mailbox's
//!   `timeZone` setting.
//! - Exchange Web Services, and `TimeZoneInfo.Id` in .NET on Windows.
//! - The registry, under `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Time Zones`.
//!
//! # Which IANA zone
//!
//! One Windows zone can cover several IANA zones: `W. Europe Standard Time` is Berlin,
//! Amsterdam, Rome, Stockholm and more. CLDR names one of them as the representative, in its
//! `territory="001"` row, and that is the zone this crate gives. All of them share the Windows
//! zone's rules, so the representative tells the right time; it is not a statement of where the
//! person is.
//!
//! The zone is given under the name the IANA database uses now (`Asia/Kolkata`, `Europe/Kyiv`),
//! not the older spelling CLDR keeps for some representatives (`Asia/Calcutta`, `Europe/Kiev`).
//! The older names survive in the IANA database only as links, and some systems leave those out
//! (Debian's and Ubuntu's `tzdata` without `tzdata-legacy`).
//!
//! # Matching
//!
//! [`iana`] matches the name exactly, as Windows writes it, case included. It does not strip the
//! prefixes some producers add (`tzone://Microsoft/`, `/Microsoft/`) and does not read display
//! names such as `(UTC-08:00) Pacific Time (US & Canada)`; trim those first. For a lookup that
//! ignores case, search [`WINDOWS_ZONES`] directly (its documentation has an example).
//!
//! # With a time zone library
//!
//! The IANA name is what a time zone library takes, for example `jiff`:
//!
//! ```ignore
//! let tz = jiff::tz::TimeZone::get(windows_zones::iana("Tokyo Standard Time").unwrap())?;
//! ```
//!
//! # Data
//!
//! The table is generated from CLDR's `common/supplemental/windowsZones.xml` by
//! `scripts/generate.py` in the repository; [`CLDR_COMMIT`] and [`CLDR_DATE`] say which CLDR
//! commit. When CLDR changes the file, a new release follows.
//!
//! CLDR data is Copyright Unicode, Inc., used under the Unicode License v3.
//!
//! # `no_std`
//!
//! The crate is `no_std`, allocates nothing and has no dependencies.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod table;

pub use table::{CLDR_COMMIT, CLDR_DATE, WINDOWS_ZONES};

/// The IANA name of the Windows zone `windows_name`, or `None` if `windows_name` is not one.
///
/// The name is matched exactly, as Windows writes it: case matters, and surrounding whitespace or
/// a `tzone://Microsoft/` prefix is not removed. A binary search over [`WINDOWS_ZONES`].
///
/// ```
/// assert_eq!(windows_zones::iana("Tokyo Standard Time"), Some("Asia/Tokyo"));
/// assert_eq!(windows_zones::iana("UTC"), Some("Etc/UTC"));
///
/// // Not Windows names.
/// assert_eq!(windows_zones::iana("tokyo standard time"), None);
/// assert_eq!(windows_zones::iana("Asia/Tokyo"), None);
/// ```
#[must_use]
pub fn iana(windows_name: &str) -> Option<&'static str> {
    WINDOWS_ZONES
        .binary_search_by_key(&windows_name, |(windows, _)| *windows)
        .ok()
        .map(|at| WINDOWS_ZONES[at].1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_is_sorted_and_names_the_zones_graph_and_outlook_send() {
        assert!(
            WINDOWS_ZONES.windows(2).all(|w| w[0].0 < w[1].0),
            "sorted for the search"
        );
        assert!(WINDOWS_ZONES.len() >= 140, "{} rows", WINDOWS_ZONES.len());
        for (windows, want) in [
            ("Pacific Standard Time", "America/Los_Angeles"),
            ("Singapore Standard Time", "Asia/Singapore"),
            ("Dateline Standard Time", "Etc/GMT+12"),
            ("Yukon Standard Time", "America/Whitehorse"),
            ("Aleutian Standard Time", "America/Adak"),
            ("Alberta Standard Time", "America/Edmonton"),
            ("West Bank Standard Time", "Asia/Hebron"),
            ("Tonga Standard Time", "Pacific/Tongatapu"),
        ] {
            assert_eq!(iana(windows), Some(want), "{}", windows);
        }
        assert_eq!(iana("Mars Standard Time"), None);
        assert_eq!(iana("pacific standard time"), None);
    }

    #[test]
    fn zones_are_named_as_the_iana_database_names_them_now() {
        assert_eq!(iana("India Standard Time"), Some("Asia/Kolkata"));
        assert_eq!(iana("FLE Standard Time"), Some("Europe/Kyiv"));
        assert_eq!(iana("Nepal Standard Time"), Some("Asia/Kathmandu"));
        for old in [
            "Asia/Calcutta",
            "Europe/Kiev",
            "Asia/Katmandu",
            "Asia/Rangoon",
            "America/Godthab",
        ] {
            assert!(
                WINDOWS_ZONES.iter().all(|(_, iana)| *iana != old),
                "{}",
                old
            );
        }
    }

    #[test]
    fn every_row_is_found_by_the_lookup() {
        for (windows, want) in WINDOWS_ZONES {
            assert_eq!(iana(windows), Some(*want), "{}", windows);
        }
    }

    #[test]
    fn the_cldr_stamp_is_a_commit_and_a_date() {
        assert_eq!(CLDR_COMMIT.len(), 40);
        assert!(CLDR_COMMIT.bytes().all(|b| b.is_ascii_hexdigit()));
        assert_eq!(CLDR_DATE.len(), 10);
    }
}
