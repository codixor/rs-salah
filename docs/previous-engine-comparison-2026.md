# Comparison with the previous engine (2026)

rs-salah replaced the previous engine (a port of prayer_time_plus) in a
downstream prayer app. Before the switch, the app's prayer times were recorded for every
day of 2026. They were then recomputed with rs-salah using the same inputs,
including the stable `Automatic` switching fix. This page summarises the
differences.

## Set

- 15 cities: Tunis, Makkah, Cairo, Karachi, Istanbul, Jakarta, London, Paris,
  Toronto, Oslo, Reykjavik, Tromsø, Sydney, Cape Town and Buenos Aires.
  Coordinates are approximate city centres.
- Three settings per city:
  - the city's automatic country method with Shafi Asr;
  - the same method with Hanafi Asr;
  - MWL with Shafi Asr.
- The high-latitude rule was `Automatic`, with no user offsets and
  nearest-minute rounding.
- 16,425 city-days and 96,282 compared prayer times. Days that neither engine
  computes are excluded (see [Polar days](#polar-days)).

## Headline

- 226 of 270 city × setting × prayer cells are within 1 min on every day.
- 26 of 45 city × setting pairs are within 1 min on every prayer and day.
- Eight cities are within 1 min on every prayer, day and setting: Tunis,
  Cairo, Karachi, Jakarta, Toronto, Sydney, Cape Town and Buenos Aires.
- 1,175 prayer times (1.2 %) differ by more than 1 min. Each has one of the
  explanations below.
- The resolved methods are unchanged, and so is the set of days that fail.

| Explanation | Times > 1 min | Largest |
|---|---|---|
| Re-sourced method value (Diyanet, Umm al-Qura, Musulmans de France) | 768 | 3 min |
| `Automatic` high-latitude switch on different days (see below) | 212 | 213 min |
| Precision at grazing Sun (see below) | 183 | 10 min |
| Night measured to the actual next or previous sunrise or sunset (near polar day) | 12 | 9 min |

## Explanations

**Re-sourced method values.** The differences are whole-minute shifts that are
the same on every day. Under MWL the same city and days agree to within 1 min.
Mean differences (rs-salah minus previous engine):

- `turkey` (Istanbul): sunrise −1, Dhuhr −1, Maghrib +2. Diyanet temkin is
  stated in [SOURCES.md](../SOURCES.md) (`turkey`).
- `makkah`: Dhuhr, Maghrib and Isha +1. Fajr is +0.5, from the angle. Fitted
  to the Umm al-Qura table (`makkah`).
- `uoif` (Paris): Maghrib −1. Fitted to the Musulmans de France timetable
  (`uoif`).

**`Automatic` high-latitude switch.** rs-salah keeps the method angle and
switches to one seventh of the night only in two cases:

- Fajr, when it is missing or falls in the first half of its night.
- Isha, when it is missing or not before the middle of the uncorrected night
  (sunset to the next Fajr before any correction).

Both judgements use uncorrected times. So each prayer switches exactly twice a
year: into the portion at one season edge, and back at the other. The
previous engine also switched twice a year, but on different days. It appears
to have used the seventh when a raw time looked degenerate, for example Isha
in hour 00.

Between the two engines' switch days, one engine shows the raw angle time and
the other the seventh. That accounts for all 212 differences, up to 1.5–3.5 h:

- London, Oslo, Reykjavik and Tromsø (whose automatic method is MWL);
- Paris under MWL.

Switch days (MWL; the previous engine's in brackets):

| City | Fajr | Isha |
|---|---|---|
| London | 05-23, 07-22 (05-22, 07-23) | 05-14, 07-29 (05-22, 07-23) |
| Paris | 06-12, 07-01 (05-20, 07-27) | 05-27, 07-15 (05-20, 07-27) |
| Oslo | 04-22, 08-22 (04-20, 08-23) | 04-16, 08-26 (04-20, 08-23) |
| Reykjavik | 04-10, 09-03 (04-07, 09-04) | 04-04, 09-07 (04-07, 09-04) |
| Tromsø | 03-27, 09-18 (03-27, 09-17) | 03-21, 09-22 (03-27, 09-17) |

In every case, the time from the other engine's rule reproduces the other
engine's time. In 170 cases it is within 1 min. In the other 39 it is within
the grazing-Sun effect below. In 3 cases (Tromsø, 17 September), rs-salah finds no
18° Fajr: the Sun's lowest altitude misses it by about 0.001°. The seventh
applies there.

**Precision at grazing Sun.** When the Sun crosses the angle almost
tangentially, a tiny difference in solar position moves the time by minutes.
This happens for:

- Fajr and Isha near the start and end of continuous twilight;
- sunrise and sunset next to polar day or night (Tromsø, up to 10 min).

rs-salah evaluates the Sun with Meeus at each event. An independent per-event
Meeus calculation matches rs-salah's raw times to within 0.5 min. Every one
of these previous-engine times is reproduced to within 13 s by taking the
declination 3.25–6.25 h away from the event, which is equivalent to evaluating
the Sun once per day. On ordinary days, the same effect stays under 1 min.

**Night measured to the actual next sunrise or sunset.** Next to polar day,
consecutive sunrises and sunsets differ by many minutes.

- rs-salah measures a seventh-of-the-night portion from the actual previous
  sunset (for Fajr) or to the actual next sunrise (for Isha).
- The previous engine used the same day's sunset or sunrise shifted by one
  day.
- This affects 12 times in Tromsø.

## Methods with their own high-latitude rule

The 15-city set above uses only methods whose high-latitude rule is
`Automatic`, so it cannot show what happens to a method whose authority uses
another rule (for example London's seventh of the night or Belgium's twilight
angle). The app's "automatic" high-latitude setting now keeps such a method's
own rule, and uses `Automatic` only for methods without one.

This second set covers every method whose own rule is not `Automatic` and
that has an official timetable in `tests/data/official/` (12 methods). Each
is computed at its timetable's location for every day of 2026, with no city
corrections or user offsets; Belgium and Kazakhstan are reached through the
app's automatic country method. The columns show:

- that the app gives exactly the method default on every time (26,280 of
  26,280);
- how far `Automatic` (what the app used before) is from it, as the largest
  difference in minutes and the number of days over 1 min, per prayer
  (F Fajr, I Isha; other prayers do not differ);
- how far the app is from the authority's published timetable on its own
  dates, as the largest difference in minutes and the number of days over
  5 min. Orléans publishes a fixed Dhuhr (13:30 / 14:30), so its Dhuhr is not
  an astronomical time. The residuals per method are discussed in
  [SOURCES.md](../SOURCES.md).

| Method | Own rule | App method setting | Days (failed) | Same as the method default | Against `Automatic`: max min / days > 1 min | Against the official timetable: max min / days > 5 min |
|---|---|---|---|---|---|---|
| belgium | TwilightAngle | auto (BE) | 365 (0 fail) | 2190/2190 | F 79/86, I 59/77 | fajr 9/2, sunrise 1/0, dhuhr 1/0, asr 1/0, maghrib 1/0, isha 23/9 |
| birmingham | SeventhOfNight | birmingham (GB) | 365 (0 fail) | 2190/2190 | F 38/91, I 111/124 | fajr 45/32, sunrise 1/0, dhuhr 1/0, asr 1/0, maghrib 1/0, isha 11/10 |
| blackburn | SeventhOfNight | blackburn (GB) | 365 (0 fail) | 2190/2190 | F 53/102, I 107/115 | fajr 29/4, sunrise 1/0, dhuhr 0/0, asr 1/0, maghrib 1/0, isha 7/4 |
| calgary | TwilightAngle | calgary (CA) | 365 (0 fail) | 2190/2190 | F 26/61 | fajr 16/30, sunrise 1/0, dhuhr 1/0, asr 1/0, maghrib 1/0, isha 1/0 |
| dordrecht | SeventhOfNight | dordrecht (NL) | 365 (0 fail) | 2190/2190 | F 50/105, I 63/118 | fajr 10/12, sunrise 3/0, dhuhr 1/0, asr 1/0, maghrib 2/0, isha 11/14 |
| kazakhstan | TwilightAngle | auto (KZ) | 365 (0 fail) | 2190/2190 | F 75/77, I 50/76 | fajr 1/0, sunrise 1/0, dhuhr 0/0, asr 1/0, maghrib 1/0, isha 1/0 |
| london | SeventhOfNight | london (GB) | 365 (0 fail) | 2190/2190 | F 40/95, I 94/127 | fajr 30/13, sunrise 1/0, dhuhr 1/0, asr 1/0, maghrib 1/0, isha 20/23 |
| mississauga | SeventhOfNight | mississauga (CA) | 365 (0 fail) | 2190/2190 | F 18/75, I 57/147 | fajr 13/4, sunrise 1/0, dhuhr 1/0, asr 1/0, maghrib 1/0, isha 13/9 |
| moscow | TwilightAngle | moscow (RU) | 365 (0 fail) | 2190/2190 | F 91/119, I 51/109 | fajr 1/0, sunrise 1/0, dhuhr 1/0, asr 1/0, maghrib 1/0, isha 18/5 |
| nurnberg | SeventhOfNight | nurnberg (DE) | 365 (0 fail) | 2190/2190 | F 60/125, I 51/116 | fajr 17/9, sunrise 2/0, dhuhr 1/0, asr 2/0, maghrib 3/0, isha 13/5 |
| orleans | TwilightAngle | orleans (FR) | 365 (0 fail) | 2190/2190 | F 7/28 | fajr 10/14, sunrise 14/11, dhuhr 54/48, asr 18/33, maghrib 5/0, isha 5/0 |
| potsdam | SeventhOfNight | potsdam (DE) | 365 (0 fail) | 2190/2190 | F 151/139, I 66/90 | fajr 24/15, sunrise 1/0, dhuhr 1/0, asr 2/0, maghrib 2/0, isha 27/14 |

## Polar days

Tromsø has 126 days per setting on which neither engine produces a full day:

- 69 on which the Sun never sets (18 May to 25 July);
- 57 on which it never rises.

How each polar rule handles them:

- `PolarRule::Unavailable` (the app's setting): rs-salah reports the same 126
  days as unavailable.
- `PolarRule::NearestLatitude` and `PolarRule::ClosestDay`: both fill all six
  times on the 69 midnight-sun days.
- On the 57 polar-night days, Fajr, sunrise, Maghrib and Isha are filled, but
  Asr stays unavailable: the Sun never reaches the Asr altitude, and the polar
  rules do not yet substitute Asr.

## Per city, setting and prayer

Each cell shows:

- the largest absolute difference in minutes;
- the median absolute difference;
- the number of days that differ by more than 1 min.

Cells with a largest difference above 1 min are in bold. Tromsø has 239
compared days (365 minus the 126 polar days).

| City | Setting | Method | Asr | Days | Fajr | Sunrise | Dhuhr | Asr | Maghrib | Isha |
|---|---|---|---|---|---|---|---|---|---|---|
| Tunis | automatic | tunisia | shafi | 365 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 |
| Tunis | automatic | tunisia | hanafi | 365 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 |
| Tunis | MWL | mwl | shafi | 365 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 |
| Makkah | automatic | makkah | shafi | 365 | 1 / 0 / 0 | 1 / 0 / 0 | **2 / 1 / 6** | 1 / 0 / 0 | **2 / 1 / 2** | **2 / 1 / 2** |
| Makkah | automatic | makkah | hanafi | 365 | 1 / 0 / 0 | 1 / 0 / 0 | **2 / 1 / 6** | 1 / 0 / 0 | **2 / 1 / 2** | **2 / 1 / 2** |
| Makkah | MWL | mwl | shafi | 365 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 |
| Cairo | automatic | egypt | shafi | 365 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 |
| Cairo | automatic | egypt | hanafi | 365 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 |
| Cairo | MWL | mwl | shafi | 365 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 |
| Karachi | automatic | karachi | shafi | 365 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 |
| Karachi | automatic | karachi | hanafi | 365 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 |
| Karachi | MWL | mwl | shafi | 365 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 |
| Istanbul | automatic | turkey | shafi | 365 | 1 / 0 / 0 | **2 / 1 / 3** | 1 / 1 / 0 | 1 / 0 / 0 | **3 / 2 / 363** | 1 / 0 / 0 |
| Istanbul | automatic | turkey | hanafi | 365 | 1 / 0 / 0 | **2 / 1 / 3** | 1 / 1 / 0 | 1 / 0 / 0 | **3 / 2 / 363** | 1 / 0 / 0 |
| Istanbul | MWL | mwl | shafi | 365 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 |
| Jakarta | automatic | indonesia | shafi | 365 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 |
| Jakarta | automatic | indonesia | hanafi | 365 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 |
| Jakarta | MWL | mwl | shafi | 365 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 |
| London | automatic | mwl | shafi | 365 | **152 / 0 / 7** | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | **113 / 0 / 14** |
| London | automatic | mwl | hanafi | 365 | **152 / 0 / 7** | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | **113 / 0 / 14** |
| London | MWL | mwl | shafi | 365 | **152 / 0 / 7** | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | **113 / 0 / 14** |
| Paris | automatic | uoif | shafi | 365 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | **2 / 1 / 8** | 1 / 0 / 0 |
| Paris | automatic | uoif | hanafi | 365 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | **2 / 1 / 8** | 1 / 0 / 0 |
| Paris | MWL | mwl | shafi | 365 | **161 / 0 / 49** | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | **88 / 0 / 19** |
| Toronto | automatic | isna | shafi | 365 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 |
| Toronto | automatic | isna | hanafi | 365 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 |
| Toronto | MWL | mwl | shafi | 365 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 |
| Oslo | automatic | mwl | shafi | 365 | **162 / 0 / 8** | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | **115 / 0 / 8** |
| Oslo | automatic | mwl | hanafi | 365 | **162 / 0 / 8** | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | **115 / 0 / 8** |
| Oslo | MWL | mwl | shafi | 365 | **162 / 0 / 8** | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | **115 / 0 / 8** |
| Reykjavik | automatic | mwl | shafi | 365 | **173 / 0 / 8** | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | **122 / 0 / 8** |
| Reykjavik | automatic | mwl | hanafi | 365 | **173 / 0 / 8** | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | **122 / 0 / 8** |
| Reykjavik | MWL | mwl | shafi | 365 | **173 / 0 / 8** | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | **122 / 0 / 8** |
| Tromsø | automatic | mwl | shafi | 239 | **213 / 0 / 11** | **8 / 0 / 16** | 1 / 0 / 0 | 1 / 0 / 0 | **10 / 1 / 20** | **162 / 0 / 13** |
| Tromsø | automatic | mwl | hanafi | 239 | **213 / 0 / 11** | **8 / 0 / 16** | 1 / 0 / 0 | 1 / 1 / 0 | **10 / 1 / 20** | **162 / 0 / 13** |
| Tromsø | MWL | mwl | shafi | 239 | **213 / 0 / 11** | **8 / 0 / 16** | 1 / 0 / 0 | 1 / 0 / 0 | **10 / 1 / 20** | **162 / 0 / 13** |
| Sydney | automatic | mwl | shafi | 365 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 |
| Sydney | automatic | mwl | hanafi | 365 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 |
| Sydney | MWL | mwl | shafi | 365 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 |
| Cape Town | automatic | egypt | shafi | 365 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 |
| Cape Town | automatic | egypt | hanafi | 365 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 |
| Cape Town | MWL | mwl | shafi | 365 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 |
| Buenos Aires | automatic | isna | shafi | 365 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 |
| Buenos Aires | automatic | isna | hanafi | 365 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 |
| Buenos Aires | MWL | mwl | shafi | 365 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 0 / 0 |
