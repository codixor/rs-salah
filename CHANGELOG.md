# Changelog

## Unreleased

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
- `HighLatitudeRule::Automatic` no longer switches abruptly at 48° latitude.
  It uses the middle of the night up to 43°, one seventh from 48° and a
  fraction that falls linearly between them; before, Fajr on 21 June (MWL)
  was 00:58 at 47.99° and 03:08 at 48.00°. Times at 48° and above are
  unchanged. Between 43° and 48°, summer Fajr is later and Isha earlier than
  in 0.1.0, and a replaced time reports `Adjusted(Automatic)`.
- `Method::Fribourg` uses `HighLatitudeRule::None`, as its own timetable
  does; its times are unchanged.
- The package no longer ships the proptest regression files.
