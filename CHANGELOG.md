# Changelog

## 0.4.4

- Keep the Hijri label continuous across skipped civil dates by using the next existing local daytime at sunset.
- Add the zone-aware HijriCalendar::evening_in method and use it in the GeoIP prayer example. The zone-free evening method remains available.
- Update the GeoIP example and test dependency to rs-geoip 0.6.3. The bundled Hijri data is unchanged.

## 0.4.3

- Enable the optional `parallel` feature for ordered prayer schedules and Yallop and Odeh crescent forecasts across dates and cities.
- Add `HijriCalendar::from_pack_file` under the separate native `hijri-mmap` feature. It uses rs-mmap 0.4.2 with a bounded snapshot and validates the entire pack.
- Update both the GeoIP prayer example and the test dependency to rs-geoip 0.6.2. The default library still depends only on Jiff.

## 0.4.2

- Add optional `hijri-live` calendar refresh with an hourly cache, verified atomic updates, and visible offline fallback. The default API stays offline.
- Add `hijri-pack update DIR` and `--live-calendar DIR` for both the Hijri and GeoIP prayer examples.

## 0.4.1

- Reject out-of-range binary Hijri day offsets without panicking, including records for other authorities.
- Use rs-geoip 0.6.1 for IPv4-mapped city clients in the prayer example. Add optional `--ramadan-isha` using the selected evening calendar and show its evidence.
- Show dates on prayers that cross civil midnight and label the current Hijri date accurately before a late sunset.

## 0.4.0

- Add optional offline country verification with rs-boundaries 0.4.0. Compare prayer coordinates with a provider label through `Coordinates::assess_country`.
- Upgrade the GeoIP example to rs-geoip 0.6.0. With `--boundaries`, suggest a Hijri authority only when one unambiguous country matches. Explicit authority choices remain available. Prayer calculations and time zones stay unchanged.
- Keep the 0.3.1 Hijri snapshot and existing Rust 1.85 library features. The optional boundary reader and GeoIP example require Rust 1.100.

## 0.3.1

- Add 32 month starts, bringing the database to 160 records for 35 authorities. All 22 Arab League members have some coverage. Saudi planning dates retain their calendar evidence label.
- Add `HijriCalendar::authorities_for_country` to list authorities from the active TSV or binary snapshot. The GeoIP example shows the available choices when there is no exact match.

## 0.3.0

- Add optional LZ4 Hijri databases, verified Zstandard installation and snapshot support in the calendar, crescent and GeoIP examples.

- Add annual Islamic observances, selectable Mawlid dates and night labels to the Hijri and GeoIP examples.

- Show sunset-aware Hijri dates, Ramadan and both Eids alongside GeoIP prayers with `--hijri`. Allow explicit authority, local calendar file and instant overrides.

- Update the library and GeoIP example lockfiles to pin-project-lite 0.2.19 after the 0.2.18 yank.
- Add Yallop and Odeh evening forecasts and optional site-specific Hijri month projections. Official records take precedence.

- Add offline Hijri conversion, local sunset rollover and authority-specific Eid lookups. Distinguish announced dates, published calendars and estimates. Load replacement month records without changing prayer method defaults.

## 0.2.1

- Bundle the `geoip_prayers` example with the crate. It reads the compact IPv4 and IPv6 city pack from `rs-geoip` 0.5.0 and uses the matched coordinates and IANA time zone to calculate local prayer times.

## 0.2.0

- `HighLatitudeRule::Automatic` no longer switches abruptly at 48° latitude.
  It uses the middle of the night up to 43°, one seventh from 48° and a
  fraction that falls linearly between them; before, Fajr on 21 June (MWL)
  was 00:58 at 47.99° and 03:08 at 48.00°. Times at 48° and above are
  unchanged under `Automatic`. Between 43° and 48°, the tighter portion
  can move Fajr later or Isha earlier. Where Midnight limits Isha, a later
  Fajr the following day can move Midnight and Isha later as well. A time
  replaced inside the band reports `Adjusted(Automatic)`.
- `Method::Fribourg` keeps the 0.1.0 automatic rule, now named
  `HighLatitudeRule::AutomaticUnblended`. It uses half the night below 48°
  and one seventh from 48°, with the same Midnight cap on Isha.
- The package no longer ships the proptest regression files.

## 0.1.0

- Prayer times (Fajr, sunrise, Dhuhr, Asr, sunset, Maghrib, Isha, midnight,
  last third) from Meeus' solar algorithms, as `jiff` zoned times.
- 60 calculation methods with sources, basis (`Method::basis`) and measured residuals in
  `SOURCES.md`.
- High-latitude rules, polar rules and the Moonsighting Committee's seasonal
  twilight.
- Qibla bearing and distance; current/next prayer and multi-day schedules.
- Examples `today` and `qibla`; release workflow for crates.io.
- High-latitude rules never put Isha before Maghrib (held at Maghrib).
- Midnight and the last third run to the next Fajr as shown (with its minute
  adjustment); `MidnightMode::SunsetToSunrise` runs to the next sunrise.
