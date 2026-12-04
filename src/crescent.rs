//! Evening crescent forecasts for 1900–2200. These are visibility predictions,
//! independent of weather, terrain and any religious authority's ruling.
use crate::{
    Coordinates,
    astro::{julian::julian_century, moon, sun},
    hijri::CalendarError,
};
use jiff::{Timestamp, civil::Date, tz::TimeZone};
use std::f64::consts::{PI, TAU};

/// Published Yallop q classes, in decreasing visibility order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Yallop {
    /// Easily visible.
    A,
    /// Visible under ideal conditions.
    B,
    /// Optical aid may be needed to locate it.
    C,
    /// Optical aid required.
    D,
    /// Below the normal optical limit.
    E,
    /// Below Yallop's limiting zone.
    F,
}
impl Yallop {
    fn class(q: f64) -> Self {
        if q > 0.216 {
            Self::A
        } else if q > -0.014 {
            Self::B
        } else if q > -0.160 {
            Self::C
        } else if q > -0.232 {
            Self::D
        } else if q > -0.293 {
            Self::E
        } else {
            Self::F
        }
    }
}
/// Published Odeh V zones.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Odeh {
    /// Unaided visibility expected.
    A,
    /// Optical visibility expected, unaided possible.
    B,
    /// Optical aid required.
    C,
    /// Visibility not expected even with optical aid.
    D,
}
impl Odeh {
    fn class(v: f64) -> Self {
        if v >= 5.65 {
            Self::A
        } else if v >= 2. {
            Self::B
        } else if v >= -0.96 {
            Self::C
        } else {
            Self::D
        }
    }
}
/// Explicit policy for turning an evening forecast into a possible month start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Criterion {
    /// Yallop A or B.
    YallopUnaided,
    /// Yallop A through D.
    YallopOptical,
    /// Odeh A.
    OdehUnaided,
    /// Odeh A through C.
    OdehOptical,
}

/// Both published tests at the same best observation time. Angles are airless.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Forecast {
    /// Geocentric ecliptic conjunction preceding sunset.
    pub conjunction: Timestamp,
    /// Local upper-limb sunset.
    pub sunset: Timestamp,
    /// First following upper-limb moonset.
    pub moonset: Timestamp,
    /// Sunset plus four ninths of the lag to moonset.
    pub best_time: Timestamp,
    /// Moon altitude minus Sun altitude, geocentric degrees.
    pub geocentric_arc: f64,
    /// Moon altitude minus Sun altitude, topocentric degrees.
    pub topocentric_arc: f64,
    /// Geocentric angular separation in degrees.
    pub geocentric_elongation: f64,
    /// Topocentric angular separation in degrees.
    pub topocentric_elongation: f64,
    /// Topocentric lunar centre altitude in degrees.
    pub moon_altitude: f64,
    /// Yallop equations 3.8–3.10, arcminutes.
    pub yallop_width: f64,
    /// Observer's semidiameter and elongation, arcminutes.
    pub odeh_width: f64,
    /// Yallop equation 6.1.
    pub q: f64,
    /// Odeh equation 2.
    pub v: f64,
    /// Yallop class.
    pub yallop: Yallop,
    /// Odeh zone.
    pub odeh: Odeh,
}
impl Forecast {
    /// Apply the selected policy without changing either paper's classification.
    pub fn meets(self, criterion: Criterion) -> bool {
        match criterion {
            Criterion::YallopUnaided => matches!(self.yallop, Yallop::A | Yallop::B),
            Criterion::YallopOptical => !matches!(self.yallop, Yallop::E | Yallop::F),
            Criterion::OdehUnaided => self.odeh == Odeh::A,
            Criterion::OdehOptical => self.odeh != Odeh::D,
        }
    }
}

/// Reason an evening does or does not have a young crescent observing interval.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Evening {
    /// Sunset is outside the waxing crescent phase.
    OutsideCrescent,
    /// Upper lunar limb already below the apparent horizon at sunset.
    MoonBelowHorizon,
    /// No descending crossing within the next 24 hours.
    NoMoonset,
    /// Positive observing interval.
    VisibleWindow(Forecast),
}

const DAY: f64 = 86400.;
const EARTH: f64 = 6378.137;
const MOON: f64 = 1737.4;
fn jd(seconds: f64) -> f64 {
    2440587.5 + seconds / DAY
}
fn stamp(seconds: f64) -> Result<Timestamp, CalendarError> {
    Timestamp::from_second(seconds.round() as i64).map_err(|_| CalendarError::InvalidDate)
}
#[derive(Clone, Copy)]
struct Vector(f64, f64, f64);
impl Vector {
    fn polar(l: f64, b: f64, r: f64) -> Self {
        Self(r * b.cos() * l.cos(), r * b.cos() * l.sin(), r * b.sin())
    }
    fn dot(self, o: Self) -> f64 {
        self.0 * o.0 + self.1 * o.1 + self.2 * o.2
    }
    fn length(self) -> f64 {
        self.dot(self).sqrt()
    }
    fn relative_to(self, o: Self) -> Self {
        Self(self.0 - o.0, self.1 - o.1, self.2 - o.2)
    }
    fn cosine(self, o: Self) -> f64 {
        (self.dot(o) / (self.length() * o.length())).clamp(-1., 1.)
    }
    fn rotate(self, e: f64) -> Self {
        Self(
            self.0,
            self.1 * e.cos() - self.2 * e.sin(),
            self.1 * e.sin() + self.2 * e.cos(),
        )
    }
}
struct Sky {
    moon: Vector,
    sun: Vector,
    phase: f64,
}
fn sky(ut: f64) -> Sky {
    let tt = ut + moon::delta_t(ut) / DAY;
    let (nut, eps) = sun::orientation(julian_century(tt));
    let (l, b, r) = moon::position(tt);
    let lon = l + nut.to_radians();
    let solar = sun::sun_position(tt);
    let sun = Vector::polar(
        solar.right_ascension_deg.to_radians(),
        solar.declination_deg.to_radians(),
        149597870.7,
    );
    let ecliptic = sun.rotate(-eps);
    let phase = (lon - ecliptic.1.atan2(ecliptic.0) + PI).rem_euclid(TAU) - PI;
    Sky {
        moon: Vector::polar(lon, b, r).rotate(eps),
        sun,
        phase,
    }
}

struct View {
    sky: Sky,
    zenith: Vector,
    moon: Vector,
    sun: Vector,
}
impl View {
    fn at(seconds: f64, site: &Coordinates) -> Self {
        let ut = jd(seconds);
        let sky = sky(ut);
        let theta = (sun::sun_position(ut).apparent_sidereal_deg + site.longitude()).to_radians();
        let phi = site.latitude().to_radians();
        let h = site.elevation_m() / 1000.;
        // WGS84 geodetic observer in the equatorial frame, in kilometres.
        let e2 = 0.006_694_379_990_14;
        let n = EARTH / (1. - e2 * phi.sin().powi(2)).sqrt();
        let radius = (n + h) * phi.cos();
        let observer = Vector(
            radius * theta.cos(),
            radius * theta.sin(),
            (n * (1. - e2) + h) * phi.sin(),
        );
        Self {
            zenith: Vector::polar(theta, phi, 1.),
            moon: sky.moon.relative_to(observer),
            sun: sky.sun.relative_to(observer),
            sky,
        }
    }
    fn alt(&self, v: Vector) -> f64 {
        self.zenith.cosine(v).asin()
    }
    fn radius(&self) -> f64 {
        (MOON / self.moon.length()).asin()
    }
    fn limb(&self, site: &Coordinates) -> f64 {
        (self.alt(self.moon) + self.radius()).to_degrees()
            + 34. / 60.
            + 0.0347 * site.elevation_m().max(0.).sqrt()
    }
}

fn bisect(mut a: f64, mut b: f64, after: impl Fn(f64) -> bool) -> f64 {
    while b - a > 0.05 {
        let mid = (a + b) / 2.;
        if after(mid) {
            b = mid;
        } else {
            a = mid;
        }
    }
    (a + b) / 2.
}
fn polynomial(w: f64) -> f64 {
    w * (-6.3226 + w * (0.7319 - 0.1018 * w))
}

/// Evaluate the young crescent on a local solar evening. No sunset is an
/// explicit error. Times are rounded to seconds after solving the crossings.
/// A positive observing interval can still be classified as invisible.
pub fn forecast(date: Date, site: &Coordinates, tz: &TimeZone) -> Result<Evening, CalendarError> {
    let set = crate::times::local_sunset(date, site, tz)
        .map_err(CalendarError::Solar)?
        .ok_or(CalendarError::NoSunset)?;
    let initial = View::at(set, site);
    if !(0.0..PI / 2.).contains(&initial.sky.phase) {
        return Ok(Evening::OutsideCrescent);
    }
    if initial.limb(site) <= 0. {
        return Ok(Evening::MoonBelowHorizon);
    }
    let below = |t| View::at(t, site).limb(site) <= 0.;
    let Some(end) = (1..=144)
        .map(|i| set + f64::from(i) * 600.)
        .find(|&t| below(t))
    else {
        return Ok(Evening::NoMoonset);
    };
    let moonset = bisect(end - 600., end, below);
    let best = set + (moonset - set) * 4. / 9.;
    let conjunction = bisect(set - 11. * DAY, set, |t| sky(jd(t)).phase >= 0.);
    let s = View::at(best, site);
    let h = s.alt(s.sky.moon);
    let geo = (h - s.alt(s.sky.sun)).to_degrees();
    let topo = (s.alt(s.moon) - s.alt(s.sun)).to_degrees();
    let cg = s.sky.moon.cosine(s.sky.sun);
    let ct = s.moon.cosine(s.sun);
    let parallax = (EARTH / s.sky.moon.length()).asin();
    // Yallop uses unprimed ARCL in (3.10). Odeh uses topocentric ARCL.
    let wy = 60. * 0.27245 * parallax.to_degrees() * (1. + h.sin() * parallax.sin()) * (1. - cg);
    let wo = 60. * s.radius().to_degrees() * (1. - ct);
    let q = (geo - 11.8371 - polynomial(wy)) / 10.;
    let v = topo - 7.1651 - polynomial(wo);
    Ok(Evening::VisibleWindow(Forecast {
        conjunction: stamp(conjunction)?,
        sunset: stamp(set)?,
        moonset: stamp(moonset)?,
        best_time: stamp(best)?,
        geocentric_arc: geo,
        topocentric_arc: topo,
        geocentric_elongation: cg.acos().to_degrees(),
        topocentric_elongation: ct.acos().to_degrees(),
        moon_altitude: s.alt(s.moon).to_degrees(),
        yallop_width: wy,
        odeh_width: wo,
        q,
        v,
        yallop: Yallop::class(q),
        odeh: Odeh::class(v),
    }))
}

#[test]
fn exact_thresholds() {
    for (x, at, above) in [
        (0.216, Yallop::B, Yallop::A),
        (-0.014, Yallop::C, Yallop::B),
        (-0.160, Yallop::D, Yallop::C),
        (-0.232, Yallop::E, Yallop::D),
        (-0.293, Yallop::F, Yallop::E),
    ] {
        assert_eq!(Yallop::class(x), at);
        assert_eq!(Yallop::class(x + 1e-9), above);
    }
    for (x, at, below) in [
        (5.65, Odeh::A, Odeh::B),
        (2., Odeh::B, Odeh::C),
        (-0.96, Odeh::C, Odeh::D),
    ] {
        assert_eq!(Odeh::class(x), at);
        assert_eq!(Odeh::class(x - 1e-9), below);
    }
}
