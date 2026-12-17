# rs-salah

Islamic prayer times, qibla direction and related calculations in Rust,
built on [`jiff`](https://crates.io/crates/jiff).

- Fajr, sunrise, Dhuhr, Asr, sunset, Maghrib, Isha, midnight and the last
  third of the night, as time-zone-aware `jiff::ZonedDateTime` values.
- 60 calculation methods. All but 12 are traced to the authority's own
  material; those 12 are carried over unverified and, with the 18 that fit
  their authority's timetable poorly, need an explicit opt-in (see
  [SOURCES.md](SOURCES.md)).
- High-latitude rules, polar day and night handling, and the Moonsighting
  Committee's seasonal twilight.
- Qibla bearing and great-circle distance.
- Hijri conversion, local sunset rollover and authority-specific Ramadan, Eid and other observance dates.
- One default dependency (`jiff`), `#![forbid(unsafe_code)]`, Rust 1.85 for the original library features. Development, CI and optional country verification use Rust 1.100.0
  with the committed `Cargo.lock`.

## Install

```toml
[dependencies]
rs-salah = "0.4.4"
jiff = "1"
```

## Optional batch calculations and file access

`parallel` enables Rayon for `parallel::prayer_times` and `parallel::forecasts`.
Pass a slice of requests for one city or many. Each result keeps its input
position, including a skipped civil date or failed forecast. Set the Ramadan
flag per request. Fewer than eight requests run serially. Keep using `days`
for a lazy schedule.

```rust
# #[cfg(feature = "parallel")]
# fn main() -> Result<(), Box<dyn std::error::Error>> {
use jiff::{civil::date, tz::TimeZone};
use rs_salah::{Coordinates, Method, Params, parallel};

let dubai = Coordinates::new(25.2, 55.27)?;
let zone = TimeZone::get("Asia/Dubai")?;
let p = Params::new(Method::Mwl);
let dates: Vec<_> = (1..=14).map(|d| (date(2026, 1, d), &dubai, &zone, &p)).collect();
let results = parallel::prayer_times(&dates);
assert_eq!(results.len(), 14);
# Ok(())
# }
# #[cfg(not(feature = "parallel"))]
# fn main() {}
```

Enable `hijri-mmap` separately on native targets with Rust 1.99 or newer.
It enables `hijri-pack` and adds
`HijriCalendar::from_pack_file("AE", "calendar/hijri.bin")`.
The safe rs-mmap reader snapshots ordinary files up to 10 MiB. Only files
the OS can prove immutable can be mapped directly. LZ4 decoding, CRC and
record validation still run. The resulting calendar owns its records.
Use a trusted installed binary, after decompressing any outer Zstandard layer.

Both features are off by default. Run
`cargo bench --features parallel --bench parallel` to compare 365 days of
prayer and visibility calculations. Set `RAYON_NUM_THREADS` to cap workers.

## Example

```rust,no_run
use jiff::civil::date;
use jiff::tz::TimeZone;
use rs_salah::{Coordinates, Madhab, Method, Params, Prayer, PrayerTimes, qibla};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let london = Coordinates::new(51.5074, -0.1278)?;
    let tz = TimeZone::get("Europe/London")?;

    let mut params = Params::new(Method::Mwl);
    params.madhab = Madhab::Hanafi;

    let times = PrayerTimes::compute(date(2026, 12, 1), &london, &tz, &params)?;
    if let Some(fajr) = times.get(Prayer::Fajr) {
        println!("Fajr: {}", fajr.strftime("%H:%M"));
    }

    if let Some(q) = qibla(&london) {
        println!("Qibla: {:.1}° from true north, {:.0} km", q.bearing_deg, q.distance_km);
    }
    Ok(())
}
```

More in [`examples/`](examples/): `cargo run --example today` and
`cargo run --example qibla`. `rs_salah::days` iterates over a date range with
one `Params`; `rs_salah::days_with_ramadan` takes a per-date callback so
Umm al-Qura's Ramadan Isha interval switches on the right days.
`PrayerTimes::current` / `PrayerTimes::next` find the current and next prayer
within that day: before Fajr `current` is `None` (look at the previous day),
and after Isha `next` is `None` (look at the next day).

A time can be missing, for example Isha in a high-latitude summer.
`PrayerTimes::status` tells whether each time was computed directly, replaced
by a high-latitude or polar rule, or is unavailable and why.

Most methods default to the `Automatic` high-latitude rule: Fajr no earlier
and Isha no later than a portion of the night set by latitude: the middle of
the night up to 43°, one seventh from 48°, and a fraction that falls linearly
between the two. It is applied every day, so times change smoothly through
the year and from one latitude to the next. If the displayed Maghrib is already later than Midnight,
`Automatic` reports Isha as unavailable with `Reason::MaghribAfterMidnight`.

Fribourg defaults to `HighLatitudeRule::AutomaticUnblended` to preserve its
local timetable and its high-latitude fallback from 0.1.0. To use the new
blend with that preset, set `params.method.high_latitude = HighLatitudeRule::Automatic`.

A date skipped entirely by the local time zone yields `Error::SkippedDate`.
In a date range, iteration continues on the next date. Polar midnight and the
last third use the following day's resolved Fajr or sunrise, including its
minute adjustment, before display rounding.

For fixed-interval Isha, the interval starts at the calculated Maghrib.
Per-prayer adjustments are applied afterwards. For example, adding ten minutes
to Maghrib alone changes a displayed 90-minute gap to 80 minutes.
Adjustments never move a prayer past its neighbour: a time stops one minute
short of the previous or next prayer, except that a time may reach Maghrib,
Isha or Midnight exactly.

Inputs are bounded: elevation -500 to 10,000 m (no horizon dip below sea
level), each adjustment total within ±180 min, Isha interval at most 300 min
and Maghrib interval at most 120 min; otherwise `compute` returns an error.
`MidnightMode::SunsetToFajr` (called "standard" by some libraries) is the
midpoint from sunset to the next Fajr.

## Hijri dates, Ramadan and Eid

At sunset, `HijriCalendar::at` uses the next existing local daytime. If a
date-line change skips a civil day, its label is skipped at sunset and
midnight does not cause another change. Use `evening_in(date, &zone)` for
the same label when setting a Ramadan interval. The zone-free `evening`
method uses ordinary Gregorian day arithmetic.

Choose the authority your community follows. A country code from rs-geoip can suggest one, but a time zone alone cannot choose it. Reuse the calendar across lookups. The bundled data is a **partial snapshot**. A later trusted TSV can be loaded without rebuilding the app.

```rust
use jiff::civil::date;
use rs_salah::hijri::{Basis, Eid, HijriCalendar};

let uae = HijriCalendar::bundled("AE")?;
let sg = HijriCalendar::bundled("SG")?;
let day = date(2026, 3, 20);
assert_eq!(uae.on(day)?.eid(), Some(Eid::Fitr));
assert!(sg.on(day)?.is_ramadan());

if let Some(eid) = uae.announced_eid(1447, Eid::Adha)? {
    assert_eq!(eid.gregorian, date(2026, 5, 27));
    assert!(matches!(eid.basis, Basis::Announced { .. }));
}
// Singapore published its 2027 timetable. A final announcement is separate.
assert!(matches!(sg.eid(1448, Eid::Fitr)?.basis, Basis::PublishedCalendar { .. }));
assert!(sg.announced_eid(1448, Eid::Fitr)?.is_none());
# Ok::<(), rs_salah::hijri::CalendarError>(())
```

- `on(date)` converts a Gregorian daytime. `gregorian(year, month, day)` converts back. `at(timestamp, &coords, &tz)` advances at local sunset, before civil midnight in most places. A missing polar sunset returns an error.
- `Basis::Announced` links to the recorded decision. `PublishedCalendar` identifies a timetable. `Estimated` uses the tabular lunar calendar constrained by nearby recorded starts. The estimate does not predict local crescent visibility. Use `announced_eid` for confirmed notifications.
- Existing prayer methods keep their behavior. If your authority changes Isha on the evening a Hijri month begins, inspect `calendar.evening(date)?` and its evidence before assigning `params.ramadan`. The daytime fasting flag can differ that evening.
- Use `HijriCalendar::tabular()` for estimates without an authority. Unknown authority IDs return an error. The library never silently substitutes another country's ruling.

Run `cargo run --example hijri -- AE 2026-03-20`. Append a trusted snapshot path to replace the bundle. Applications can pass its contents to `HijriCalendar::from_tsv`. These paths and `HijriCalendar::bundled` stay offline.

### Automatic Hijri updates

Enable `hijri-live` to load the calendar from [hijri.zaad.live](https://hijri.zaad.live/hijri.tsv).
The Worker checks eligible publishers during the last five projected days of
each lunar month. Coverage varies by authority. Look at the date's `Basis` to
distinguish official decisions from published calendars and estimates.

```rust,no_run
# #[cfg(feature = "hijri-live")]
# {
use rs_salah::hijri::pack::{LiveCalendar, RefreshStatus};

let snapshot = LiveCalendar::load("app-data/hijri");
match snapshot.status() {
    RefreshStatus::Cached(err) => eprintln!("Using the previous calendar ({err})"),
    RefreshStatus::Bundled(err) => eprintln!("Using the bundled calendar ({err})"),
    _ => {}
}
let calendar = snapshot.calendar("AE")?;
let fitr = calendar.gregorian(1448, 10, 1)?;
println!("{} {:?}", fitr.gregorian, fitr.basis);
# }
# Ok::<(), rs_salah::hijri::CalendarError>(())
```

Call `load` on startup, on resume or from an hourly timer on a blocking thread.
Reuse the returned snapshot across authorities. Each call validates the local
pack. A successful check keeps it fresh for one hour across app restarts.
Reloading picks up corrections. Already opened calendars stay unchanged.
The library starts no background service.

When due, the client fetches [SHA256SUMS](https://hijri.zaad.live/SHA256SUMS).
If the installed digest matches, it updates the check time and skips the pack
download. Otherwise it verifies the compressed and installed SHA-256 hashes,
checks the full calendar and atomically replaces `hijri.bin`. The archive
stays in memory. Use an application-owned directory and serialize updates.
HTTPS with the system trust store authenticates the Worker. The checksums
come from the same origin. Requests refuse redirects and time out after ten
seconds each. Linux builds need OpenSSL development headers and pkg-config.

```sh
cargo run --locked --features hijri-live --example hijri -- AE 2026-03-20 --live-calendar app-data/hijri
cargo run --locked --features hijri-live --example geoip_prayers -- ip-city-packed-paged.bin 1.178.20.0 mwl --live-calendar app-data/hijri
cargo run --locked --features hijri-live --bin hijri-pack -- update app-data/hijri
```

The last command forces an immediate check and exits with an error if it
fails. This is useful for scheduled jobs that must detect a failed refresh.

See the [government and community source directory](https://github.com/codixor/rs-salah/blob/main/docs/hijri-sources.md), [machine-readable inventory](https://github.com/codixor/rs-salah/blob/main/docs/hijri-sources.csv) and [month records](https://github.com/codixor/rs-salah/blob/main/data/hijri.tsv).

### Offline Hijri database

Download [the 0.4.4 database and checksums](https://github.com/codixor/rs-salah/releases/tag/v0.4.4).
All 22 Arab League members have at least one record. Check [coverage by month and evidence type](https://github.com/codixor/rs-salah/blob/main/docs/hijri-sources.md#arab-league-coverage). The reviewed TSV remains the editable source. CI and version tags build a
`hijri-calendar` workflow artifact containing `hijri.bin`, `hijri.bin.zst` and
`SHA256SUMS`. The same builder accepts a trusted replacement TSV. Use a fresh
output directory for each build.

```sh
cargo run --locked --features hijri-install --bin hijri-pack -- build data/hijri.tsv calendar
cargo run --locked --features hijri-pack --example hijri -- AE 2026-08-25 calendar/hijri.bin
```

For distribution, copy just `hijri.bin.zst` and obtain its 64-digit SHA-256
from a trusted copy of `SHA256SUMS`. Substitute that digest below.

```sh
cargo run --locked --features hijri-install --bin hijri-pack -- install hijri.bin.zst DOWNLOAD_SHA256
cargo run --locked --features hijri-pack --example geoip_prayers -- ip-city-packed-paged.bin 1.178.20.0 mwl --hijri --calendar hijri.bin
```

- **Reader**. Enable `hijri-pack` for `HijriCalendar::from_pack(authority, bytes)`.
  `from_snapshot` accepts either installed bytes or TSV. Reuse the returned
  calendar across lookups. The small database uses one `lz4_flex` block decoded
  in memory at open. No Zstd library is needed in a reader-only app.
- **Updates**. Enable `hijri-install` for `hijri::pack::install_zstd(path, digest)`
  and the CLI. The installer verifies the download, decompresses it, checks
  the complete database and atomically replaces the adjacent `.bin`. Only
  then does it delete the download. Reopen the calendar after updating.
  Serialize installs in an application-owned directory.
- **Contents**. Version 1 preserves every authority, month start, evidence
  type and source URL. Dates of observances, forecasts and local sunset are
  calculated on demand. The decoded record limit is 8 MiB. The installer
  limits the download and installed file to 10 MiB each.
- **Scope**. The bundled calendar and plain TSV work with default features.
  The pack is a snapshot. No client polling or automatic Worker conversion
  is enabled. Verify the source of updates independently of the internal CRC.


### Islamic observances and the Prophet's birthday

Both examples show the selected Hijri year's observances. They default to Mawlid
on 12 Rabi al-Awwal. Pass `--mawlid 17` for the 17th or `--mawlid off` to omit it.
Choose this convention separately from the country or moon-sighting authority.
For example, [Singapore MUIS](https://www.muis.gov.sg/resources/islamic-calendar/)
uses the 12th and [IMAM-US](https://imam-us.org/birth-anniversary-of-prophet-muhammad-pbuhhp-imam-jafar-al-sadiq-p-1445-a-h)
observes the 17th.

```sh
cargo run --example hijri -- AE 2026-08-25
cargo run --example hijri -- AE 2026-08-30 --mawlid 17
```

| Hijri month | Observances in the examples |
|---|---|
| Muharram | Islamic New Year (1), Tasu'a (9), Ashura (10) |
| Rabi al-Awwal | Mawlid (12 or 17) |
| Rajab | Isra and Mi'raj (27) |
| Sha'ban | Mid-Sha'ban (15) |
| Ramadan | First fasting day (1), Nuzul al-Quran in some communities (17), 27th night |
| Shawwal | Eid al-Fitr (1) |
| Dhu al-Hijjah | Tarwiyah (8), Arafah (9), Eid al-Adha (10), Tashriq (11 through 13) |

Each row gives the Gregorian daytime. A night begins at the preceding sunset.
The 27th night is one possible Laylat al-Qadr. [Dar al-Ifta](https://www.dar-alifta.org/en/article/details/261/the-night-of-power-happy-is-the-one-who-will-be-rewarded)
explains the tradition of seeking it during the last ten nights. Observance
varies by community. For pilgrimage in Mecca, use the Saudi month decision.
An announced month establishes the date under the chosen convention. Check
local government notices separately for public holidays and days off.

```rust
use rs_salah::hijri::{HijriCalendar, MawlidDate, Observance};

let calendar = HijriCalendar::bundled("AE")?;
let choice = MawlidDate::Twelfth;
let birthday = calendar.observance(1448, Observance::Mawlid(choice))?;
assert_eq!(birthday.gregorian.to_string(), "2026-08-25");
assert_eq!(birthday.observance(Some(choice)), Some(Observance::Mawlid(choice)));
assert_eq!(Observance::annual(Some(choice)).count(), 16);
# Ok::<(), rs_salah::hijri::CalendarError>(())
```

Use `HijriCalendar::at` for the local sunset boundary and inspect
`HijriDate::basis` for the underlying month evidence.

### Crescent visibility and official updates

Use an explicit observation site and criterion for missing months. Both models are available for every suitable evening. The calendar keeps recorded decisions and published timetables ahead of projections.

```rust
use jiff::{civil::date, tz::TimeZone};
use rs_salah::{Coordinates, crescent::{self, Criterion, Evening}, hijri::{Eid, HijriCalendar}};

let dubai = Coordinates::new(25.2048, 55.2708)?;
let zone = TimeZone::get("Asia/Dubai")?;
if let Evening::VisibleWindow(f) = crescent::forecast(date(2027, 3, 9), &dubai, &zone)? {
    println!("{:?} q={:.3}, {:?} V={:.3}", f.yallop, f.q, f.odeh, f.v);
}

// For a refreshed database, start with HijriCalendar::from_tsv("AE", text)?.
let calendar = HijriCalendar::bundled("AE")?
    .with_visibility(1448, &dubai, &zone, Criterion::OdehUnaided)?;
let planning_date = calendar.eid(1448, Eid::Fitr)?;
let confirmed_only = calendar.announced_eid(1448, Eid::Fitr)?;
# let _ = (planning_date, confirmed_only);
# Ok::<(), Box<dyn std::error::Error>>(())
```

Compare forecasts in Dubai using `cargo run --example crescent -- 2027-03-09 25.2048 55.2708 Asia/Dubai AE`. Replace `AE` with `-` for projections without authority records, or append a downloaded TSV path after `AE`.

Use `Basis::Predicted` for a visibility estimate. Its `adjusted` flag tells you when nearby starts constrained the forecast to preserve 29 or 30 days. Weather, terrain and the authority's observation policy can change the outcome.

To refresh a calendar, validate a trusted TSV with from_tsv and rebuild the projection. See the [calculation notes and reference checks](https://github.com/codixor/rs-salah/blob/main/docs/crescent.md).

## Prayer times from an IP address

The `geoip_prayers` example uses
the compact IPv4 and IPv6 city pack from `rs-geoip` 0.6.3. It passes the
approximate coordinates and IANA time zone from the pack to `PrayerTimes::compute`
and calculates the date in that zone.

Download `ip-city-packed-paged.bin.zst` and verify it against `SHA256SUMS`.
From the unpacked crate or repository root, use Rust 1.100 or newer to install
the downloaded pack and run the example for
the release's Dubai IPv4 and IPv6 samples. Both use the Muslim World League
calculation method (`mwl`). [Pack and checksums](https://github.com/codixor/rs-geoip/releases/tag/v0.6.3)

```sh
cargo install rs-geoip --version '=0.6.3' --locked --features city-install,build --bin lookup_ip_city_pack_paged
lookup_ip_city_pack_paged --install-zst ip-city-packed-paged.bin.zst
cargo run --locked --example geoip_prayers -- ip-city-packed-paged.bin 1.178.20.0 mwl
cargo run --locked --example geoip_prayers -- ip-city-packed-paged.bin 2001:67c:2040:: mwl
```

The installer removes the archive after a successful install. Both example runs
read the installed `.bin` and print the same six times in `Asia/Dubai`.
IPv4-mapped IPv6 clients use their IPv4 city record. For a flat pack, use `ip-city-packed.lz4` as the path and add `--flat`.
The release pack uses [IP Geolocation by DB-IP](https://db-ip.com/) and [GeoNames](https://www.geonames.org/).
See its [data notice](https://github.com/codixor/rs-geoip/releases/download/v0.6.3/DATA-NOTICE.txt) for attribution.

Pass `--zone Asia/Dubai` to override the pack. For a legacy pack or a city
without a recognized zone, provide `--zone`. Add `--local` only when the device
is in the correct time zone for this location. Country-only or unmatched IP
results need coordinates from another source. Choose the prayer method separately.
For example, `AE` alone cannot choose between `dubai` and `emirates`.

### Verify a country offline

Download one [rs-boundaries 0.4.0 world pack](https://github.com/codixor/rs-boundaries/releases/tag/v0.4.0),
verify its SHA256SUMS and keep its data notice. Pass the local path to the
example. No network access or additional Cargo feature is needed to run it.

```sh
cargo run --locked --example geoip_prayers -- ip-city-packed-paged.bin 1.178.20.0 mwl --boundaries boundaries.bin --hijri --at 2026-03-19T20:00:00+04:00
```

The output shows the provider, every boundary ID, the comparison status and
a verified country when available. A verified country requires exactly one
two-letter boundary country matching the provider. Even an agreement can
overlap a second country. When verification is requested, missing coverage,
empty or conflicting results, policy differences and overlapping countries
require an explicit `--authority` for Hijri output. Use `--authority tabular`
for estimates. A supplied authority always takes precedence. A missing or
invalid boundary file fails the request. Omitting the option keeps the original
provider-only suggestion.

Country checks never move the coordinates, select a prayer method, change
the clock or establish which community a person follows. An IP coordinate
can be wrong even when both country labels agree.

For library use, enable `country-verification` on Rust 1.100. The default
library still depends only on jiff. Open the map once and reuse it.

```rust
# #[cfg(feature = "country-verification")]
# fn compare() -> Result<(), Box<dyn std::error::Error>> {
use rs_salah::{Coordinates, boundaries::{Boundaries, CountryPolicy}};
let map = Boundaries::open("boundaries.bin")?;
let point = Coordinates::new(25.2048, 55.2708)?;
let evidence = point.assess_country(&map, Some("AE"))?;
let suggestion = evidence.select(CountryPolicy::RequireAgreement);
println!("{suggestion:?}");
# Ok(())
# }
```

### Show Hijri dates with local prayers

Add `--hijri` to suggest the exact two-letter country authority from the IP lookup.
If only scoped IDs exist, the example lists them and waits for an explicit
choice on the next invocation. Use `--authority IQ-SUNNI`, `--authority LB-DAR`,
`--authority LY-COUNCIL` or `--authority YE-ADEN` when appropriate. Applications
can list the choices in a bundled or replacement snapshot with
`HijriCalendar::authorities_for_country(country, bytes)`.

The example uses the same coordinates and IANA zone for local sunset. It shows
the daytime Hijri date, whether that daytime is in Ramadan, and the annual
observances with their month evidence. After sunset it also shows the new Hijri date and the
Gregorian daytime that follows. Estimates and published timetables can change.

For example, at 20:00 in Dubai on 19 March 2026, the daytime was 30 Ramadan.
The UAE had already entered 1 Shawwal at sunset. Eid prayers were the next morning.

```sh
cargo run --locked --example geoip_prayers -- ip-city-packed-paged.bin 1.178.20.0 mwl --hijri --at 2026-03-19T20:00:00+04:00
```

- Omit `--at` to use the current instant.
- Use `--authority SG` to follow Singapore's decisions while keeping the same location and prayer method.
- Use `--calendar trusted-months.tsv` or, with `--features hijri-pack` on Cargo, `--calendar hijri.bin` for an offline snapshot. To check for updates automatically, enable `hijri-live` and pass `--live-calendar DIR` instead.
- Use `--mawlid 12`, `--mawlid 17` or `--mawlid off` to select the birthday convention.
- Any calendar option enables Hijri output. If the suggested authority has no records, choose a supported authority or use `--authority tabular` for estimates.

IP locations are approximate. Confirm the authority and location before relying on a sunset boundary.
A zone override never chooses an authority. When sunset falls after midnight, the current
Hijri date can still correspond to the preceding daytime. Prayer times on a different
civil day include their date. Where there is no local sunset, the instant lookup reports
that limitation.

### Ramadan Isha

The `makkah` method uses the regular 90-minute interval by default and prints a reminder.
Pass `--ramadan-isha` to use the selected calendar at the sunset associated with the
schedule date. This enables Hijri output and applies 120 minutes on Ramadan evenings,
including the evening before the first fast. The evening date and its evidence are
printed so you can distinguish estimates from announcements. An explicit authority
overrides the country suggestion. Other methods reject this option.

```sh
cargo run --locked --example geoip_prayers -- ip-city-packed-paged.bin 1.178.20.0 makkah --authority SA --ramadan-isha --at 2026-03-01T12:00:00Z
```

## Methods

Every method lists its authority, source document or URL, the date it was
checked and its basis in [SOURCES.md](SOURCES.md):

- `stated`: the authority publishes the angles or intervals.
- `fitted`: the values were fitted to the authority's official timetable.
- `fitted (poor)`: the best fit still misses the authority's timetable by
  more than 5 min on some days; each such method says by how much in its
  documentation.
- `unverified`: no official source could be reached; the values are carried
  over from the prayer_time_plus presets (MIT), not independently verified.

`Method::basis` returns this basis in code (`Basis::Stated`, `Fitted`,
`FittedPoor` or `Unverified`). A `FittedPoor` or `Unverified` method needs
`Params::new(method).allow_unverified()`; without it, `PrayerTimes::compute`
returns `Error::UnverifiedMethod`. `Params::custom` takes your own
`MethodParams` and needs no opt-in.

`Method::from_id` accepts the ids listed there (for example `"mwl"`,
`"isna"`, `"makkah"`, `"karachi"`, `"turkey"`, `"moonsighting"`).
`Params::method` holds editable angles, intervals and offsets for custom
setups. `Params`, `MethodParams` and `Adjustments` may gain fields in later
versions: build them with `Params::new`, `Params::custom`,
`MethodParams::new` and `Adjustments::new`, then set fields.

## Measured accuracy

- **Solar events.** Sunrise, solar noon and sunset agree with the NOAA Solar
  Calculator within 30 s (60 s above 60° latitude) in 42 cases (7 places,
  6 dates each). Solar coordinates reproduce Meeus' Example 25.a within
  0.01°. NOAA's algorithm also derives from Meeus, so this checks the
  implementation rather than providing an independent ephemeris.
- **Official timetables.** 42 published timetables (7,908 times) are
  checked in `tests/methods.rs`. Methods whose values the authority states
  match within 60 s. Fitted methods are pinned to their recorded per-day
  residuals within 30 s, and SOURCES.md lists the maximum and median residual
  per prayer. Eighteen methods, marked "poor", miss by more than 5 min on
  some days, mostly in high-latitude summers where the authority applies a
  rule this crate does not model (a one-third-of-the-night limit, fixed
  summer caps, or Fajr a fixed time before sunrise). Two are not
  high-latitude effects: Tajikistan publishes Asr about two hours before
  Maghrib rather than from the shadow length, and the Orléans mosque's
  sunrise is set by hand (Fajr + 90 min in places).
- **Moonsighting Committee.** The seasonal Fajr and Isha match the
  committee's published timetables within about 1 min on 2,920 days in
  8 cities between 24.9° N and 64.8° N.

## Written fresh

rs-salah is written from scratch. The astronomy follows Jean Meeus,
*Astronomical Algorithms* (2nd ed.), and the method rules follow the
authorities' published texts and timetables. No code was copied or
mechanically translated from other prayer-time libraries.

## References

- Jean Meeus, *Astronomical Algorithms*, 2nd edition, Willmann-Bell, 1998.
- NOAA Global Monitoring Laboratory, Solar Calculator (reference data for
  the tests).
- The method authorities listed in [SOURCES.md](SOURCES.md).

## Acknowledgements

The values of the methods marked `unverified` come from the
[prayer_time_plus](https://pub.dev/packages/prayer_time_plus) presets,
Copyright (c) 2026 abdulwahed-s, MIT licence. Its copyright and permission
notice is reproduced at the end of [SOURCES.md](SOURCES.md).

## Licence

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT licence ([LICENSE-MIT](LICENSE-MIT))

at your option.

Unless you explicitly state otherwise, any contribution intentionally
submitted for inclusion in the work by you, as defined in the Apache-2.0
licence, shall be dual licensed as above, without any additional terms or
conditions.
