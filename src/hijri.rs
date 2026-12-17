//! Hijri civil estimates, authority-specific month starts and local sunset.
//!
//! A date labels the Gregorian daytime. Its religious evening starts at the
//! preceding local sunset. Select an authority explicitly. A time zone alone
//! cannot identify whose announcement a community follows.

mod observance;
#[cfg(feature = "hijri-pack")]
pub mod pack;
pub use observance::{MawlidDate, Observance};

use crate::{
    Coordinates, Error,
    crescent::{Criterion, Evening, forecast},
};
use jiff::{
    Span, Timestamp,
    civil::{Date, date},
    tz::TimeZone,
};
use std::collections::BTreeMap;
use std::fmt;

/// Reviewed decisions and published calendars. Replace the complete snapshot with a newer
/// trusted copy using [HijriCalendar::from_tsv] without rebuilding the crate.
pub const ANNOUNCEMENTS: &str = include_str!("../data/hijri.tsv");

const END: i64 = 9000 * 12;
fn epoch() -> Date {
    date(622, 7, 19)
}
fn offset(d: Date) -> i64 {
    epoch().duration_until(d).as_secs() / 86400
}
fn index(year: i16, month: u8) -> Result<i64, CalendarError> {
    if !(1..=9000).contains(&year) || !(1..=12).contains(&month) {
        return Err(CalendarError::InvalidDate);
    }
    Ok((i64::from(year) - 1) * 12 + i64::from(month) - 1)
}

// Friday epoch, 30-year civil cycle. Count completed common years, leap
// days, then alternating 30/29-day months within the current year.
fn civil(i: i64) -> i64 {
    let (y, m) = (i / 12, i % 12);
    354 * y + (11 * (y + 1) + 3) / 30 + 29 * m + (m + 1) / 2
}

/// Errors in calendar selection, data or conversion.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CalendarError {
    /// Date outside AH 1 through 9000, or nonexistent month or day.
    InvalidDate,
    /// No records for this authority. Choose the civil fallback explicitly.
    UnknownAuthority,
    /// Malformed, duplicate or mutually inconsistent month starts.
    InvalidRecord {
        /// One-based input line.
        line: usize,
    },
    /// Invalid, damaged or unsupported binary calendar snapshot.
    InvalidPack,
    /// No actual sunset on this local civil date. Choose a community rule.
    NoSunset,
    /// Solar calculations have a narrower supported range than date conversion.
    Solar(Error),
}
impl fmt::Display for CalendarError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidDate => f.write_str("invalid or unsupported calendar date"),
            Self::UnknownAuthority => f.write_str("no records for this Hijri authority"),
            Self::InvalidRecord { line } => {
                write!(f, "invalid or conflicting Hijri record on line {line}")
            }
            Self::InvalidPack => f.write_str("invalid Hijri pack or missing hijri-pack feature"),
            Self::NoSunset => f.write_str("no local sunset on this date"),
            Self::Solar(e) => e.fmt(f),
        }
    }
}
impl std::error::Error for CalendarError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Solar(e) => Some(e),
            _ => None,
        }
    }
}

/// The first daytime of each festival.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Eid {
    /// 1 Shawwal.
    Fitr,
    /// 10 Dhu al-Hijjah.
    Adha,
}

/// Evidence for the returned day. Only trusted decisions and calendars belong in
/// the input file. Parsing verifies consistency and cannot authenticate a URL.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Basis<'a> {
    /// Civil estimate constrained by any nearby known month starts.
    Estimated,
    /// A local visibility forecast, never a declaration.
    Predicted {
        /// Selected visibility threshold.
        criterion: Criterion,
        /// A neighbouring boundary forced a different day to keep months 29 or 30 days long.
        adjusted: bool,
    },
    /// At least one required boundary comes from a published timetable.
    PublishedCalendar {
        /// Authority identifier in the selected data.
        authority: &'a str,
        /// Publication establishing day one.
        source: &'a str,
        /// Day 30 also depends on the following month's publication.
        next_source: Option<&'a str>,
    },
    /// Derived entirely from recorded final decisions.
    Announced {
        /// Authority identifier in the selected data.
        authority: &'a str,
        /// Decision establishing day one.
        source: &'a str,
        /// Day 30 also requires the following month's decision.
        next_source: Option<&'a str>,
    },
}

/// A local Gregorian daytime and its Hijri equivalent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HijriDate<'a> {
    /// Gregorian daytime label, even when queried the previous evening.
    pub gregorian: Date,
    /// Hijri year.
    pub year: i16,
    /// Muharram is 1, Ramadan is 9, Shawwal is 10 and Dhu al-Hijjah is 12.
    pub month: u8,
    /// One-based day of the month.
    pub day: u8,
    /// Whether the result follows recorded decisions or is estimated.
    pub basis: Basis<'a>,
}
impl HijriDate<'_> {
    /// Whether the result falls in Ramadan. Check the basis before relying on it.
    #[must_use]
    pub fn is_ramadan(self) -> bool {
        self.month == 9
    }
    /// The festival starting on this date, if any. Check the basis for confirmation.
    #[must_use]
    pub fn eid(self) -> Option<Eid> {
        [Eid::Fitr, Eid::Adha]
            .into_iter()
            .find(|&eid| Observance::Eid(eid).month_day() == (self.month, self.day))
    }
}

#[derive(Clone, Debug)]
enum Origin {
    Publication {
        decision: bool,
        source: String,
    },
    Prediction {
        criterion: Criterion,
        adjusted: bool,
    },
}

#[derive(Clone, Debug)]
struct Start {
    day: i64,
    origin: Origin,
}

impl Start {
    fn basis<'a>(&'a self, authority: &'a str, next: Option<&'a Start>) -> Basis<'a> {
        use Origin::*;
        match (&self.origin, next.map(|s| &s.origin)) {
            (
                Prediction {
                    criterion,
                    adjusted,
                },
                other,
            ) => Basis::Predicted {
                criterion: *criterion,
                adjusted: *adjusted || matches!(other, Some(Prediction { adjusted: true, .. })),
            },
            (
                _,
                Some(Prediction {
                    criterion,
                    adjusted,
                }),
            ) => Basis::Predicted {
                criterion: *criterion,
                adjusted: *adjusted,
            },
            (
                Publication {
                    decision: true,
                    source,
                },
                None,
            ) => Basis::Announced {
                authority,
                source,
                next_source: None,
            },
            (
                Publication {
                    decision: true,
                    source,
                },
                Some(Publication {
                    decision: true,
                    source: next,
                }),
            ) => Basis::Announced {
                authority,
                source,
                next_source: Some(next),
            },
            (Publication { source, .. }, None) => Basis::PublishedCalendar {
                authority,
                source,
                next_source: None,
            },
            (Publication { source, .. }, Some(Publication { source: next, .. })) => {
                Basis::PublishedCalendar {
                    authority,
                    source,
                    next_source: Some(next),
                }
            }
        }
    }
}

/// One authority at a time, with a deterministic offline civil estimate for gaps.
#[derive(Clone, Debug)]
pub struct HijriCalendar {
    authority: String,
    starts: BTreeMap<i64, Start>,
}
impl HijriCalendar {
    /// Pure tabular Islamic civil calendar. Every result is estimated.
    #[must_use]
    pub fn tabular() -> Self {
        Self {
            authority: String::new(),
            starts: BTreeMap::new(),
        }
    }

    /// Select one authority from the bundled data, e.g. AE or SG.
    pub fn bundled(authority: &str) -> Result<Self, CalendarError> {
        Self::from_tsv(authority, ANNOUNCEMENTS)
    }

    /// Read a complete trusted snapshot. Each non-comment row has six
    /// tab-separated fields: authority, AH year, month number, Gregorian day
    /// one (YYYY-MM-DD), kind (decision or calendar), and HTTPS source URL. Authority IDs are ASCII
    /// letters, digits and hyphens, matched case-insensitively. Use distinct
    /// IDs for different communities. Any bad row rejects the entire snapshot.
    /// Replace a corrected row before loading. No network access is performed.
    pub fn from_tsv(authority: &str, text: &str) -> Result<Self, CalendarError> {
        select(parse_records(text)?, authority)
    }

    /// Read a trusted TSV or, with the `hijri-pack` feature, an installed binary snapshot.
    /// Install Zstandard downloads before using this method.
    pub fn from_snapshot(authority: &str, bytes: &[u8]) -> Result<Self, CalendarError> {
        select(snapshot_records(bytes)?, authority)
    }

    /// List sorted exact and scoped IDs for a two-letter country in a trusted
    /// TSV or installed pack. Pass `ANNOUNCEMENTS.as_bytes()` for the bundle.
    /// An empty list means there is no matching ID. Let users choose a scoped
    /// authority even when only one is recorded for their country.
    pub fn authorities_for_country(
        country: &str,
        bytes: &[u8],
    ) -> Result<Vec<String>, CalendarError> {
        let records = snapshot_records(bytes)?;
        if country.len() != 2 || !country.bytes().all(|b| b.is_ascii_alphabetic()) {
            return Ok(Vec::new());
        }
        Ok(records
            .into_keys()
            .filter(|id| {
                id.split('-')
                    .next()
                    .is_some_and(|prefix| prefix.eq_ignore_ascii_case(country))
            })
            .collect())
    }

    /// Project missing months of one AH year at an explicit observing site.
    ///
    /// Returns a fresh calendar. Any earlier projection is discarded, so sites
    /// and policies cannot accidentally mix. Includes the adjacent boundaries.
    /// Recorded decisions and timetables are fixed. Look for the first qualifying
    /// evening near each civil start, then enforce 29/30-day months. Without a
    /// usable observation window the ordinary estimated fallback remains.
    pub fn with_visibility(
        &self,
        year: i16,
        site: &Coordinates,
        tz: &TimeZone,
        criterion: Criterion,
    ) -> Result<Self, CalendarError> {
        let first = index(year, 1)?;
        let mut out = self.clone();
        out.starts
            .retain(|_, s| matches!(s.origin, Origin::Publication { .. }));
        for i in first.saturating_sub(1).max(0)..=(first + 12).min(END - 1) {
            if out.starts.contains_key(&i) {
                continue;
            }
            for delta in -4..=3 {
                let evening = epoch()
                    .checked_add(Span::new().days(civil(i) + delta))
                    .map_err(|_| CalendarError::InvalidDate)?;
                match forecast(evening, site, tz) {
                    Ok(Evening::VisibleWindow(f)) if f.meets(criterion) => {
                        let proposed = offset(evening) + 1;
                        let (lo, hi) = bounds(&out.starts, i);
                        let day = proposed.clamp(lo, hi);
                        out.starts.insert(
                            i,
                            Start {
                                day,
                                origin: Origin::Prediction {
                                    criterion,
                                    adjusted: day != proposed,
                                },
                            },
                        );
                        break;
                    }
                    Err(CalendarError::NoSunset) => break,
                    Err(e) => return Err(e),
                    _ => {}
                }
            }
        }
        Ok(out)
    }

    fn start(&self, i: i64) -> i64 {
        if let Some(s) = self.starts.get(&i) {
            return s.day;
        }
        let (lo, hi) = bounds(&self.starts, i);
        civil(i).clamp(lo, hi)
    }

    fn resolve(&self, i: i64, day: u8, gregorian: Date) -> HijriDate<'_> {
        let next = self.starts.get(&(i + 1)).filter(|_| day == 30);
        let basis = match self.starts.get(&i) {
            Some(s) if day < 30 || next.is_some() => s.basis(&self.authority, next),
            _ => Basis::Estimated,
        };
        HijriDate {
            gregorian,
            year: (i / 12 + 1) as i16,
            month: (i % 12 + 1) as u8,
            day,
            basis,
        }
    }

    /// Convert a Gregorian daytime. Missing declarations remain estimates.
    pub fn on(&self, date: Date) -> Result<HijriDate<'_>, CalendarError> {
        let n = offset(date);
        if !(0..civil(END)).contains(&n) {
            return Err(CalendarError::InvalidDate);
        }
        let (mut lo, mut hi) = (0, END);
        while hi - lo > 1 {
            let mid = (lo + hi) / 2;
            if self.start(mid) <= n {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        Ok(self.resolve(lo, (n - self.start(lo) + 1) as u8, date))
    }

    /// Convert a Hijri date to its Gregorian daytime and include the evidence.
    pub fn gregorian(&self, year: i16, month: u8, day: u8) -> Result<HijriDate<'_>, CalendarError> {
        let i = index(year, month)?;
        let start = self.start(i);
        if day == 0 || i64::from(day) > self.start(i + 1) - start {
            return Err(CalendarError::InvalidDate);
        }
        let date = epoch()
            .checked_add(Span::new().days(start + i64::from(day) - 1))
            .map_err(|_| CalendarError::InvalidDate)?;
        Ok(self.resolve(i, day, date))
    }

    /// Local Eid daytime, including estimates. Adha uses this authority's month.
    pub fn eid(&self, year: i16, eid: Eid) -> Result<HijriDate<'_>, CalendarError> {
        self.observance(year, Observance::Eid(eid))
    }

    /// Only return an Eid date backed by a recorded decision for that month.
    pub fn announced_eid(
        &self,
        year: i16,
        eid: Eid,
    ) -> Result<Option<HijriDate<'_>>, CalendarError> {
        let d = self.eid(year, eid)?;
        Ok(matches!(d.basis, Basis::Announced { .. }).then_some(d))
    }

    /// Resolve an instant at the local, elevation-adjusted astronomical sunset
    /// to the nearest second. Prayer adjustments, displayed rounding and polar
    /// substitutions are excluded. Returns an error when there is no sunset.
    pub fn at(
        &self,
        at: Timestamp,
        coords: &Coordinates,
        tz: &TimeZone,
    ) -> Result<HijriDate<'_>, CalendarError> {
        let daytime = crate::times::hijri_daytime(at, coords, tz)
            .map_err(CalendarError::Solar)?
            .ok_or(CalendarError::NoSunset)?;
        self.on(daytime)
    }

    /// Return the label for the next existing local daytime after this evening.
    /// A civil date skipped by the zone is rejected as input and skipped as
    /// output. This computes a date label, not a sunset time. Use [Self::at]
    /// for an instant, including in regions where the Sun may not set.
    pub fn evening_in(&self, date: Date, tz: &TimeZone) -> Result<HijriDate<'_>, CalendarError> {
        self.on(crate::times::evening_daytime(date, tz).map_err(CalendarError::Solar)?)
    }

    /// Hijri date beginning at the sunset associated with this Gregorian day.
    /// This zone-free convenience uses the next Gregorian date. Use
    /// [Self::evening_in] when local civil dates can be skipped.
    /// For an evening-based Ramadan Isha rule, check this result's basis and
    /// pass its Ramadan flag to the prayer calculation.
    pub fn evening(&self, date: Date) -> Result<HijriDate<'_>, CalendarError> {
        self.on(date.tomorrow().map_err(|_| CalendarError::InvalidDate)?)
    }
}

// Each missing month must fit between both neighboring decisions in 29/30
// day steps. Clamping the civil sequence between these envelopes preserves
// the same step bounds, so projections cannot skip or repeat a Hijri day.
fn bounds(starts: &BTreeMap<i64, Start>, i: i64) -> (i64, i64) {
    use std::ops::Bound::{Excluded, Unbounded};
    let (a, x) = starts
        .range(..i)
        .next_back()
        .map_or((0, 0), |(&j, s)| (j, s.day));
    let (b, y) = starts
        .range((Excluded(i), Unbounded))
        .next()
        .map_or((END, civil(END)), |(&j, s)| (j, s.day));
    (
        (x + 29 * (i - a)).max(y - 30 * (b - i)),
        (x + 30 * (i - a)).min(y - 29 * (b - i)),
    )
}

type Records = BTreeMap<String, BTreeMap<i64, Start>>;

fn snapshot_records(bytes: &[u8]) -> Result<Records, CalendarError> {
    if bytes.starts_with(b"RSHJ\0") {
        #[cfg(feature = "hijri-pack")]
        return pack::decode(bytes);
        #[cfg(not(feature = "hijri-pack"))]
        return Err(CalendarError::InvalidPack);
    }
    parse_records(std::str::from_utf8(bytes).map_err(|_| CalendarError::InvalidPack)?)
}

fn select(mut all: Records, authority: &str) -> Result<HijriCalendar, CalendarError> {
    let authority = authority.to_ascii_uppercase();
    let starts = all
        .remove(&authority)
        .ok_or(CalendarError::UnknownAuthority)?;
    Ok(HijriCalendar { authority, starts })
}

fn parse_records(text: &str) -> Result<Records, CalendarError> {
    let mut all = BTreeMap::<String, BTreeMap<i64, Start>>::new();
    for (n, line) in text.lines().enumerate() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let bad = || CalendarError::InvalidRecord { line: n + 1 };
        let mut fields = line.split('\t');
        let id = fields.next().ok_or_else(bad)?;
        let year = fields.next().and_then(|v| v.parse().ok()).ok_or_else(bad)?;
        let month = fields.next().and_then(|v| v.parse().ok()).ok_or_else(bad)?;
        let raw = fields.next().ok_or_else(bad)?;
        let d = raw.parse::<Date>().map_err(|_| bad())?;
        let decision = match fields.next() {
            Some("decision") => true,
            Some("calendar") => false,
            _ => return Err(bad()),
        };
        let source = fields.next().ok_or_else(bad)?;
        if fields.next().is_some() || raw != d.to_string() {
            return Err(bad());
        }
        let i = index(year, month).map_err(|_| bad())?;
        insert_record(&mut all, id, i, offset(d), decision, source).ok_or_else(bad)?;
    }
    Ok(all)
}

// Both input formats must validate every authority, including unselected rows.
fn insert_record(
    all: &mut Records,
    id: &str,
    i: i64,
    day: i64,
    decision: bool,
    source: &str,
) -> Option<()> {
    let host = source.strip_prefix("https://")?.split('/').next()?;
    if !(0..END).contains(&i)
        || host.is_empty()
        || !host
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b".-".contains(&c))
        || source.chars().any(|c| c.is_whitespace() || c.is_control())
        || id.is_empty()
        || !id.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
    {
        return None;
    }
    let starts = all.entry(id.to_ascii_uppercase()).or_default();
    let (lo, hi) = bounds(starts, i);
    if starts.contains_key(&i) || !(lo..=hi).contains(&day) {
        return None;
    }
    starts.insert(
        i,
        Start {
            day,
            origin: Origin::Publication {
                decision,
                source: source.into(),
            },
        },
    );
    Some(())
}
