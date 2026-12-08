//! Windows time zone names, as Outlook, Exchange and Microsoft Graph write them (`Pacific Standard
//! Time`), to the IANA names the rest of the world uses (`America/Los_Angeles`): an iCalendar
//! `TZID` from Outlook, a Graph event's `timeZone`, a Windows registry key.
//!
//! The table is CLDR's `windowsZones.xml`, one row per Windows zone: its `territory="001"` mapping,
//! the zone CLDR names as that Windows zone's representative. No dependencies, `no_std`.
//!
//! ```
//! assert_eq!(windows_zones::iana("Pacific Standard Time"), Some("America/Los_Angeles"));
//! assert_eq!(windows_zones::iana("Europe/Paris"), None);
//! ```
//!
//! CLDR data is Copyright Unicode, Inc., used under the Unicode License v3.

#![no_std]
#![forbid(unsafe_code)]

mod table;

pub use table::{CLDR_COMMIT, WINDOWS_ZONES};

/// The IANA name of the Windows zone `windows_name`, matched exactly as Windows writes it (case
/// matters); `None` for a name that is not a Windows zone.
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
}
