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
