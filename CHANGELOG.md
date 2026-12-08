# Changelog

All notable changes to this crate are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the crate follows
[Semantic Versioning](https://semver.org/).

## [0.2.0] - 2026-12-09

### Changed

- Zones are given under their current IANA names, read from CLDR's `bcp47/timezone.xml`:
  `Asia/Kolkata`, `Europe/Kyiv`, `Asia/Kathmandu`, `Asia/Yangon`, `America/Nuuk`,
  `America/Argentina/Buenos_Aires` and `America/Indiana/Indianapolis` instead of their older
  spellings, which a tz database without its backward links (Ubuntu's `tzdata` without
  `tzdata-legacy`) does not know.

## [0.1.1] - 2026-12-08

### Added

- `CLDR_DATE`, the date of the CLDR commit the table was generated from.
- Crate documentation: where Windows names turn up, which IANA zone is returned, matching rules,
  and use with a time zone library.

## [0.1.0] - 2026-12-08

### Added

- `iana`, the IANA name of a Windows time zone name.
- `WINDOWS_ZONES`, the table, generated from CLDR `windowsZones.xml` at
  unicode-org/cldr `c4bb2c19` (2026-10-09).
- `CLDR_COMMIT`, the CLDR commit the table was generated from.

[0.1.1]: https://github.com/Bardo-DE/windows-zones/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/Bardo-DE/windows-zones/releases/tag/v0.1.0
