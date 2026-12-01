//! Calculation methods: the published rules of each authority, as data.
//!
//! Each row's source is recorded in `SOURCES.md`.

use crate::params::{Adjustments, HighLatitudeRule};

/// How Isha is found.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum IshaRule {
    /// The Sun's centre this many degrees below the horizon after sunset.
    Angle(f64),
    /// A fixed interval from the calculated Maghrib, before per-prayer minute
    /// adjustments. Maghrib and Isha each receive their own adjustment after
    /// the interval calculation. For example, adding ten minutes to Maghrib
    /// alone reduces the displayed gap by ten minutes. The Ramadan interval
    /// follows the same order.
    Interval {
        /// Minutes after Maghrib.
        minutes: u16,
        /// Minutes after Maghrib during Ramadan, when it differs.
        ramadan_minutes: Option<u16>,
    },
}

/// How Maghrib is found.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum MaghribRule {
    /// Maghrib is at sunset.
    Sunset,
    /// The Sun's centre this many degrees below the horizon after sunset.
    Angle(f64),
    /// A fixed number of minutes after sunset.
    Interval(u16),
}

/// How the night is measured for Midnight and the last third.
///
/// The end of the night is the next Fajr or sunrise as shown, including its
/// minute adjustment, before the final display rounding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MidnightMode {
    /// From sunset to the next Fajr. Every method uses it, including
    /// [`Method::Tehran`] and [`Method::Jafari`]: the University of Tehran's
    /// timetables put midnight halfway from sunset to the next Fajr. (Some
    /// libraries call the sunset-to-sunrise night "standard"; this crate
    /// names both modes by their end points.)
    SunsetToFajr,
    /// From sunset to the next sunrise.
    SunsetToSunrise,
}

/// How a method's values are sourced; see [`Method::basis`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Basis {
    /// The authority states the values, and its timetable (where one
    /// exists) is matched within about a minute.
    Stated,
    /// Fitted to the authority's official timetable (or stated, with
    /// offsets fitted), matching it within about a minute on the tested
    /// days.
    Fitted,
    /// Fitted, but the authority's timetable is still missed by more than
    /// 5 min on some days, mostly Fajr and Isha at high latitudes, where it
    /// follows a rule the engine does not model. Check the method's own
    /// documentation before relying on it.
    FittedPoor,
    /// No official source was reachable: the values are carried over from
    /// the prayer_time_plus presets (MIT) and are not independently
    /// verified.
    Unverified,
}

/// The parameters a method defines.
///
/// Build one with [`MethodParams::new`] or from [`Method::params`], then set
/// fields; new fields may be added in later versions.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct MethodParams {
    /// Fajr: degrees of the Sun's centre below the horizon.
    pub fajr_angle: f64,
    /// Isha rule.
    pub isha: IshaRule,
    /// Maghrib rule.
    pub maghrib: MaghribRule,
    /// The method's own per-prayer minute adjustments.
    pub adjustments: Adjustments,
    /// Whether sunrise and sunset include the horizon dip for elevation.
    pub elevation: bool,
    /// Default high-latitude rule.
    pub high_latitude: HighLatitudeRule,
    /// How the night is measured for Midnight and the last third.
    pub midnight: MidnightMode,
    /// Fajr and Isha from the Moonsighting Committee's seasonal functions of
    /// latitude and day of the year, combined with the Fajr angle and an
    /// Isha angle as the committee describes. Only the Moonsighting
    /// Committee method sets it; `Params::shafaq` picks the Isha variant.
    pub seasonal: bool,
}

/// A calculation method.
///
/// [`Method::id`] is a stable identifier, the preset key used by downstream apps.
/// Every value is sourced in `SOURCES.md`, including its basis (`stated`,
/// `fitted` to the authority's timetable, or `unverified`). `unverified`
/// values are carried over from the prayer_time_plus presets (MIT) and are
/// not independently verified.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Method {
    /// Muslim World League (Islamic Fiqh Academy, Makkah).
    Mwl,
    /// Egyptian General Authority of Survey.
    Egypt,
    /// University of Islamic Sciences (Jamia Uloom Islamia Banuri Town), Karachi.
    Karachi,
    /// Islamic Society of North America (Fiqh Council of North America).
    Isna,
    /// North America: the Fiqh Council of North America's 15° rule, the same values
    /// as [`Method::Isna`].
    NorthAmerica,
    /// Umm al-Qura calendar (KACST), Makkah.
    UmmAlQura,
    /// Moonsighting Committee Worldwide: seasonal Fajr and Isha.
    MoonsightingCommittee,
    /// Islamic Affairs and Charitable Activities Department (IACAD), Dubai.
    Dubai,
    /// General Authority of Islamic Affairs, Endowments and Zakat (Awqaf), UAE.
    Emirates,
    /// Kuwait (unverified: no official source reachable).
    Kuwait,
    /// Ministry of Endowments and Islamic Affairs, Qatar.
    Qatar,
    /// Majlis Ugama Islam Singapura (MUIS).
    Singapore,
    /// JAKIM e-Solat, Malaysia.
    Malaysia,
    /// Malaysia, second variant (unverified: no official source found).
    Malaysia2,
    /// Kementerian Agama (Ministry of Religious Affairs), Indonesia.
    Indonesia,
    /// Diyanet İşleri Başkanlığı (Presidency of Religious Affairs), Türkiye.
    Turkey,
    /// Institute of Geophysics, University of Tehran.
    Tehran,
    /// Shia Ithna-Ashari, Leva Institute, Qum (unverified: no official source
    /// reachable).
    Jafari,
    /// Ministry of Religious Affairs, Tunisia (unverified: no official table
    /// reachable).
    Tunisia,
    /// Ministry of Religious Affairs and Waqfs, Algeria (unverified: no official
    /// source reachable).
    Algeria,
    /// Ministry of Habous and Islamic Affairs, Morocco (Rabat). Fitted on one
    /// season only (October and November 2026); the published times are UTC+0.
    Morocco,
    /// Ministry of Habous and Islamic Affairs, Morocco (Azrou). Fitted on one
    /// season only (October and November 2026); the published times are UTC+0.
    Azrou,
    /// Sudan (unverified: no official source reachable).
    Sudan,
    /// Libya (unverified: no official source reachable).
    Libya,
    /// Palestine (unverified: no official source reachable).
    Palestine,
    /// Syria (unverified: no official source reachable).
    Syria,
    /// Iraq (unverified: no official source reachable).
    Iraq,
    /// Ministry of Awqaf, Islamic Affairs and Holy Places, Jordan. Fitted on one
    /// season only (2026-11-30 to 12-31).
    Jordan,
    /// Ministry of Endowments and Religious Affairs, Oman.
    Oman,
    /// Oman, Muscat variant (unverified: no separate official source).
    OmanMuscat,
    /// Spiritual Administration of Muslims of Kazakhstan (ҚМДБ).
    Kazakhstan,
    /// Islamic Centre of the Republic of Tajikistan.
    ///
    /// Poor fit: misses its official timetable by up to 24 min (Asr) on
    /// some days; see `SOURCES.md`. The published Asr is about two hours
    /// before Maghrib rather than a shadow length, so no Asr school matches
    /// it.
    Tajikistan,
    /// Maldives (unverified: no official source reachable).
    Maldives,
    /// Spiritual Administration of Muslims of the Moscow Region (DUMMO): fitted to
    /// its 2025 timetable (the 2020 statement of 16°/15° differs from it).
    ///
    /// Poor fit: misses its official timetable by up to 18 min (Isha) on
    /// some days; see `SOURCES.md`.
    Moscow,
    /// East London Mosque (London Unified Prayer Timetable). The fit reproduces
    /// this city's own table and sits at a search bound (Fajr offset −30 min); the
    /// angles are not physical, so do not use it elsewhere.
    ///
    /// Poor fit: misses its official timetable by up to 30 min (Fajr) on
    /// some days; see `SOURCES.md`.
    London,
    /// Birmingham Central Mosque. The fit reproduces this city's own table and sits
    /// at a search bound (Fajr offset −30 min); the angles are not physical, so do
    /// not use it elsewhere.
    ///
    /// Poor fit: misses its official timetable by up to 45 min (Fajr) on
    /// some days; see `SOURCES.md`.
    Birmingham,
    /// Jaame Masjid, Blackburn. The fit reproduces this city's own table and sits
    /// at a search bound (Fajr offset −30 min); the angles are not physical, so do
    /// not use it elsewhere.
    ///
    /// Poor fit: misses its official timetable by up to 29 min (Fajr) on
    /// some days; see `SOURCES.md`.
    Blackburn,
    /// Islamisches Zentrum Aachen (Bilal Moschee).
    ///
    /// Poor fit: misses its official timetable by up to 31 min (Fajr) on
    /// some days; see `SOURCES.md`.
    Aachen,
    /// Islamisches Zentrum München.
    ///
    /// Poor fit: misses its official timetable by up to 32 min (Fajr) on
    /// some days; see `SOURCES.md`.
    Munchen,
    /// Verein der Muslime in Potsdam (Al-Faruk Moschee).
    ///
    /// Poor fit: misses its official timetable by up to 27 min (Isha) on
    /// some days; see `SOURCES.md`.
    Potsdam,
    /// A.I.K.F. mosque, Nürnberg. The fit reproduces this city's own table and sits
    /// at a search bound (Fajr offset −30 min); the angles are not physical, so do
    /// not use it elsewhere.
    ///
    /// Poor fit: misses its official timetable by up to 17 min (Fajr) on
    /// some days; see `SOURCES.md`.
    Nurnberg,
    /// Islamische Glaubensgemeinschaft in Österreich (IGGÖ).
    ///
    /// Poor fit: misses its official timetable by up to 36 min (Fajr) on
    /// some days; see `SOURCES.md`.
    Austria,
    /// Exécutif des Musulmans de Belgique (EMB).
    ///
    /// Poor fit: misses its official timetable by up to 23 min (Isha) on
    /// some days; see `SOURCES.md`.
    Belgium,
    /// Shoura, Assemblée de la Communauté Musulmane du Luxembourg.
    Luxembourg,
    /// Islámská nadace v Praze / v Brně (unified Czech timetable).
    Czech,
    /// Föderation islamischer Dachorganisationen Schweiz (FIDS).
    Switzerland,
    /// Association des Musulmans de Fribourg.
    ///
    /// Poor fit: misses its official timetable by up to 14 min (Isha) on
    /// some days; see `SOURCES.md`.
    Fribourg,
    /// Musulmans de France (formerly UOIF).
    Uoif,
    /// Grande Mosquée de Paris. Fitted on November 2026 only, including the fixed
    /// Isha 87 min after Maghrib; other seasons are unverified.
    Paris,
    /// Mosquée du Mirail, Toulouse.
    ///
    /// Poor fit: misses its official timetable by up to 6 min (Maghrib) on
    /// some days; see `SOURCES.md`.
    Toulouse,
    /// Grande Mosquée de Lyon.
    Lyon,
    /// Mosquée An-Nasr, Orléans.
    ///
    /// Poor fit: misses its official timetable by up to 18 min (Asr) on
    /// some days; see `SOURCES.md`. The mosque's calendar is hand-set
    /// (sunrise is Fajr + 90 min in places) and drifts against the Sun.
    Orleans,
    /// Mosquée Al-Salam, Montréal.
    Montreal,
    /// Windsor Islamic Association.
    Windsor,
    /// Islamic Information Society of Calgary.
    ///
    /// Poor fit: misses its official timetable by up to 16 min (Fajr) on
    /// some days; see `SOURCES.md`.
    Calgary,
    /// ISNA Canada, Islamic Centre of Canada, Mississauga.
    ///
    /// Poor fit: misses its official timetable by up to 13 min (Fajr) on
    /// some days; see `SOURCES.md`.
    Mississauga,
    /// Korea Muslim Federation, Seoul Central Mosque.
    SouthKorea,
    /// Moskee Essalam, Rotterdam. Fitted on one season only (2026-11-30 to 12-29).
    Rotterdam,
    /// Moskee Arrahmaan, Dordrecht.
    ///
    /// Poor fit: misses its official timetable by up to 11 min (Isha) on
    /// some days; see `SOURCES.md`.
    Dordrecht,
    /// Moskee Anwar-e-Madinah, Eindhoven.
    ///
    /// Poor fit: misses its official timetable by up to 40 min (Isha) on
    /// some days; see `SOURCES.md`.
    Eindhoven,
    /// Caller-defined: starts from the MWL parameters; edit `Params::method`.
    Custom,
}

impl Method {
    /// Every method, in table order.
    pub const ALL: &'static [Method] = &[
        Method::Mwl,
        Method::Egypt,
        Method::Karachi,
        Method::Isna,
        Method::NorthAmerica,
        Method::UmmAlQura,
        Method::MoonsightingCommittee,
        Method::Dubai,
        Method::Emirates,
        Method::Kuwait,
        Method::Qatar,
        Method::Singapore,
        Method::Malaysia,
        Method::Malaysia2,
        Method::Indonesia,
        Method::Turkey,
        Method::Tehran,
        Method::Jafari,
        Method::Tunisia,
        Method::Algeria,
        Method::Morocco,
        Method::Azrou,
        Method::Sudan,
        Method::Libya,
        Method::Palestine,
        Method::Syria,
        Method::Iraq,
        Method::Jordan,
        Method::Oman,
        Method::OmanMuscat,
        Method::Kazakhstan,
        Method::Tajikistan,
        Method::Maldives,
        Method::Moscow,
        Method::London,
        Method::Birmingham,
        Method::Blackburn,
        Method::Aachen,
        Method::Munchen,
        Method::Potsdam,
        Method::Nurnberg,
        Method::Austria,
        Method::Belgium,
        Method::Luxembourg,
        Method::Czech,
        Method::Switzerland,
        Method::Fribourg,
        Method::Uoif,
        Method::Paris,
        Method::Toulouse,
        Method::Lyon,
        Method::Orleans,
        Method::Montreal,
        Method::Windsor,
        Method::Calgary,
        Method::Mississauga,
        Method::SouthKorea,
        Method::Rotterdam,
        Method::Dordrecht,
        Method::Eindhoven,
        Method::Custom,
    ];

    /// The method's parameters.
    pub fn params(self) -> MethodParams {
        match self {
            Method::Mwl => angles(18.0, 17.0),
            Method::Egypt => angles(19.5, 17.5),
            Method::Karachi => angles(18.0, 18.0),
            Method::Isna => angles(15.0, 15.0),
            Method::NorthAmerica => angles(15.0, 15.0),
            Method::UmmAlQura => MethodParams {
                fajr_angle: 18.4,
                isha: IshaRule::Interval {
                    minutes: 90,
                    ramadan_minutes: Some(120),
                },
                adjustments: adj(0, 0, 1, 0, 1, 1),
                ..BASE
            },
            // moonsighting.com/how-we.html: Zuhr 5 min after zenith, Maghrib
            // 3 min after sunset; Fajr and Isha are compared with 18°.
            Method::MoonsightingCommittee => MethodParams {
                fajr_angle: 18.0,
                isha: IshaRule::Angle(18.0),
                adjustments: adj(0, 0, 5, 0, 3, 0),
                high_latitude: HighLatitudeRule::None,
                seasonal: true,
                ..BASE
            },
            Method::Dubai => angles(18.2, 18.2).with(adj(0, -4, 3, 1, 3, 0)),
            Method::Emirates => angles(18.3, 18.0).with(adj(0, -4, 2, 0, 3, 0)),
            Method::Kuwait => angles(18.0, 17.5),
            Method::Qatar => MethodParams {
                fajr_angle: 18.2,
                isha: IshaRule::Interval {
                    minutes: 90,
                    ramadan_minutes: None,
                },
                adjustments: adj(0, 0, 0, 0, 2, 2),
                ..BASE
            },
            Method::Singapore => angles(19.8, 18.1).with(adj(0, 1, 2, 1, 1, 0)),
            Method::Malaysia => angles(18.0, 18.0).with(adj(2, -1, 3, 2, 2, 2)),
            Method::Malaysia2 => angles(20.0, 18.46).with(adj(0, 0, 3, 2, 1, 0)),
            Method::Indonesia => angles(20.0, 18.0).with(adj(2, -2, 2, 2, 2, 2)),
            Method::Turkey => angles(18.0, 17.0).with(adj(0, -7, 5, 4, 7, 0)),
            Method::Tehran => MethodParams {
                fajr_angle: 17.7,
                isha: IshaRule::Angle(14.0),
                maghrib: MaghribRule::Angle(4.5),
                ..BASE
            },
            Method::Jafari => MethodParams {
                fajr_angle: 16.0,
                isha: IshaRule::Angle(14.0),
                maghrib: MaghribRule::Angle(4.0),
                ..BASE
            },
            Method::Tunisia => MethodParams {
                fajr_angle: 18.0,
                isha: IshaRule::Angle(18.0),
                maghrib: MaghribRule::Interval(1),
                adjustments: adj(-1, 0, 7, 0, 0, 1),
                ..BASE
            },
            Method::Algeria => MethodParams {
                fajr_angle: 18.0,
                isha: IshaRule::Angle(17.0),
                maghrib: MaghribRule::Interval(3),
                ..BASE
            },
            Method::Morocco => angles(19.1, 17.0).with(adj(0, -3, 5, 0, 4, 0)),
            Method::Azrou => angles(19.1, 17.0).with(adj(0, -7, 5, 0, 8, 0)),
            Method::Sudan => angles(18.12, 17.88).with(adj(0, 3, 3, 0, 0, 0)),
            Method::Libya => angles(18.3, 18.35).with(adj(0, 0, 4, 0, 4, 0)),
            Method::Palestine => angles(20.11, 17.9).with(adj(0, -5, 0, 0, 4, 0)),
            Method::Syria => angles(19.5, 17.5),
            Method::Iraq => angles(18.0, 17.0).with(adj(0, 0, 5, 3, 2, 0)),
            Method::Jordan => angles(18.1, 18.0).with(adj(0, -7, 0, 0, 7, 0)),
            Method::Oman => angles(17.9, 18.1).with(adj(0, 0, 5, 5, 5, 0)),
            Method::OmanMuscat => angles(17.74, 18.229).with(adj(0, 1, 6, 6, 6, 0)),
            Method::Kazakhstan => MethodParams {
                fajr_angle: 15.0,
                isha: IshaRule::Angle(15.0),
                adjustments: adj(0, -5, 5, 5, 5, 0),
                high_latitude: HighLatitudeRule::TwilightAngle,
                ..BASE
            },
            Method::Tajikistan => MethodParams {
                fajr_angle: 15.3,
                isha: IshaRule::Interval {
                    minutes: 90,
                    ramadan_minutes: None,
                },
                adjustments: adj(-11, 0, 0, 1, 9, 9),
                ..BASE
            },
            Method::Maldives => angles(19.0, 19.0).with(adj(0, -1, 4, 1, 1, 1)),
            Method::Moscow => MethodParams {
                fajr_angle: 18.0,
                isha: IshaRule::Angle(14.6),
                adjustments: adj(0, -5, 5, 0, 5, 6),
                high_latitude: HighLatitudeRule::TwilightAngle,
                ..BASE
            },
            Method::London => MethodParams {
                fajr_angle: 10.7,
                isha: IshaRule::Angle(14.1),
                adjustments: adj(-30, -3, 5, 1, 3, 1),
                high_latitude: HighLatitudeRule::SeventhOfNight,
                ..BASE
            },
            Method::Birmingham => MethodParams {
                fajr_angle: 10.0,
                isha: IshaRule::Angle(15.2),
                adjustments: adj(-30, 0, 5, 0, 0, -8),
                high_latitude: HighLatitudeRule::SeventhOfNight,
                ..BASE
            },
            Method::Blackburn => MethodParams {
                fajr_angle: 10.1,
                isha: IshaRule::Angle(15.0),
                adjustments: adj(-30, 0, 5, 0, 5, -3),
                high_latitude: HighLatitudeRule::SeventhOfNight,
                ..BASE
            },
            Method::Aachen => angles(18.0, 17.0).with(adj(-13, -4, 6, 2, 5, 11)),
            Method::Munchen => MethodParams {
                high_latitude: HighLatitudeRule::None,
                ..angles(15.6, 14.7).with(adj(-13, -7, 5, 4, 7, 7))
            },
            Method::Potsdam => MethodParams {
                fajr_angle: 14.7,
                isha: IshaRule::Angle(14.1),
                adjustments: adj(-22, -5, 5, 3, 5, 20),
                high_latitude: HighLatitudeRule::SeventhOfNight,
                ..BASE
            },
            Method::Nurnberg => MethodParams {
                fajr_angle: 13.4,
                isha: IshaRule::Angle(12.8),
                adjustments: adj(-30, -7, 5, 4, 7, 21),
                high_latitude: HighLatitudeRule::SeventhOfNight,
                ..BASE
            },
            Method::Austria => MethodParams {
                high_latitude: HighLatitudeRule::TwilightAngle,
                ..angles(18.0, 16.0).with(adj(9, -7, 5, 4, 7, -7))
            },
            Method::Belgium => MethodParams {
                fajr_angle: 18.0,
                isha: IshaRule::Angle(15.7),
                adjustments: adj(0, -2, 0, 1, 2, 11),
                high_latitude: HighLatitudeRule::TwilightAngle,
                ..BASE
            },
            Method::Luxembourg => MethodParams {
                high_latitude: HighLatitudeRule::None,
                ..angles(12.9, 12.8)
            },
            Method::Czech => MethodParams {
                high_latitude: HighLatitudeRule::None,
                ..angles(12.0, 12.0).with(adj(-1, -4, 4, 0, 3, 0))
            },
            Method::Switzerland => angles(18.0, 16.0).with(adj(0, -7, 5, 4, 7, 0)),
            // The association's table follows the 14.9° angle through the
            // summer with no night-portion bound.
            Method::Fribourg => MethodParams {
                high_latitude: HighLatitudeRule::None,
                ..angles(14.9, 11.2).with(adj(0, 0, 1, 1, 1, 19))
            },
            Method::Uoif => angles(12.0, 12.0).with(adj(-5, 0, 5, 0, 3, 5)),
            Method::Paris => MethodParams {
                fajr_angle: 15.9,
                isha: IshaRule::Interval {
                    minutes: 87,
                    ramadan_minutes: None,
                },
                adjustments: adj(0, 0, 5, -1, 3, 3),
                ..BASE
            },
            Method::Toulouse => MethodParams {
                fajr_angle: 15.0,
                isha: IshaRule::Angle(15.0),
                maghrib: MaghribRule::Interval(5),
                adjustments: adj(0, 0, 1, 0, 0, 0),
                ..BASE
            },
            Method::Lyon => angles(14.4, 13.6).with(adj(0, 0, 6, 1, 3, 0)),
            Method::Orleans => MethodParams {
                fajr_angle: 13.1,
                isha: IshaRule::Interval {
                    minutes: 90,
                    ramadan_minutes: None,
                },
                adjustments: adj(-5, 1, 0, 6, 5, 5),
                high_latitude: HighLatitudeRule::TwilightAngle,
                ..BASE
            },
            Method::Montreal => angles(15.0, 15.0),
            Method::Windsor => angles(16.5, 15.0).with(adj(0, -3, 0, 0, 3, 0)),
            Method::Calgary => MethodParams {
                fajr_angle: 11.5,
                isha: IshaRule::Interval {
                    minutes: 90,
                    ramadan_minutes: None,
                },
                adjustments: adj(-12, 0, 0, 0, 0, 0),
                high_latitude: HighLatitudeRule::TwilightAngle,
                ..BASE
            },
            Method::Mississauga => MethodParams {
                fajr_angle: 12.9,
                isha: IshaRule::Angle(16.9),
                adjustments: adj(-24, 0, 5, 0, 3, -8),
                high_latitude: HighLatitudeRule::SeventhOfNight,
                ..BASE
            },
            Method::SouthKorea => angles(18.0, 17.0),
            Method::Rotterdam => angles(18.0, 16.0).with(adj(0, -7, 5, 4, 7, 0)),
            Method::Dordrecht => MethodParams {
                fajr_angle: 11.2,
                isha: IshaRule::Angle(12.0),
                adjustments: adj(-18, 0, 1, 0, 0, 17),
                high_latitude: HighLatitudeRule::SeventhOfNight,
                ..BASE
            },
            Method::Eindhoven => MethodParams {
                high_latitude: HighLatitudeRule::MiddleOfNight,
                ..angles(18.0, 10.1).with(adj(0, 0, 0, 2, 4, 30))
            },
            Method::Custom => Method::Mwl.params(),
        }
    }

    /// How the method's values are sourced. Details, residuals and links
    /// for each method are in `SOURCES.md`.
    pub fn basis(self) -> Basis {
        match self {
            Method::Mwl
            | Method::Egypt
            | Method::Isna
            | Method::NorthAmerica
            | Method::Indonesia
            | Method::Kazakhstan
            | Method::Switzerland => Basis::Stated,
            Method::Tajikistan
            | Method::Moscow
            | Method::London
            | Method::Birmingham
            | Method::Blackburn
            | Method::Aachen
            | Method::Munchen
            | Method::Potsdam
            | Method::Nurnberg
            | Method::Austria
            | Method::Belgium
            | Method::Fribourg
            | Method::Toulouse
            | Method::Orleans
            | Method::Calgary
            | Method::Mississauga
            | Method::Dordrecht
            | Method::Eindhoven => Basis::FittedPoor,
            Method::Kuwait
            | Method::Malaysia2
            | Method::Jafari
            | Method::Tunisia
            | Method::Algeria
            | Method::Sudan
            | Method::Libya
            | Method::Palestine
            | Method::Syria
            | Method::Iraq
            | Method::OmanMuscat
            | Method::Maldives => Basis::Unverified,
            Method::Custom => Method::Mwl.basis(),
            _ => Basis::Fitted,
        }
    }

    /// The method's stable identifier, e.g. `"makkah"`.
    pub fn id(self) -> &'static str {
        match self {
            Method::Mwl => "mwl",
            Method::Egypt => "egypt",
            Method::Karachi => "karachi",
            Method::Isna => "isna",
            Method::NorthAmerica => "north_america",
            Method::UmmAlQura => "makkah",
            Method::MoonsightingCommittee => "moonsighting",
            Method::Dubai => "dubai",
            Method::Emirates => "emirates",
            Method::Kuwait => "kuwait",
            Method::Qatar => "qatar",
            Method::Singapore => "singapore",
            Method::Malaysia => "malaysia",
            Method::Malaysia2 => "malaysia2",
            Method::Indonesia => "indonesia",
            Method::Turkey => "turkey",
            Method::Tehran => "tehran",
            Method::Jafari => "jafari",
            Method::Tunisia => "tunisia",
            Method::Algeria => "algeria",
            Method::Morocco => "morocco",
            Method::Azrou => "azrou",
            Method::Sudan => "sudan",
            Method::Libya => "libya",
            Method::Palestine => "palestine",
            Method::Syria => "syria",
            Method::Iraq => "iraq",
            Method::Jordan => "jordan",
            Method::Oman => "oman",
            Method::OmanMuscat => "omanMuscat",
            Method::Kazakhstan => "kazakhstan",
            Method::Tajikistan => "tajikistan",
            Method::Maldives => "maldives",
            Method::Moscow => "moscow",
            Method::London => "london",
            Method::Birmingham => "birmingham",
            Method::Blackburn => "blackburn",
            Method::Aachen => "aachen",
            Method::Munchen => "munchen",
            Method::Potsdam => "potsdam",
            Method::Nurnberg => "nurnberg",
            Method::Austria => "austria",
            Method::Belgium => "belgium",
            Method::Luxembourg => "luxembourg",
            Method::Czech => "czech",
            Method::Switzerland => "switzerland",
            Method::Fribourg => "fribourg",
            Method::Uoif => "uoif",
            Method::Paris => "paris",
            Method::Toulouse => "toulouse",
            Method::Lyon => "lyon",
            Method::Orleans => "orleans",
            Method::Montreal => "montreal",
            Method::Windsor => "windsor",
            Method::Calgary => "calgary",
            Method::Mississauga => "mississauga",
            Method::SouthKorea => "southkorea",
            Method::Rotterdam => "rotterdam",
            Method::Dordrecht => "dordrecht",
            Method::Eindhoven => "eindhoven",
            Method::Custom => "custom",
        }
    }

    /// The method with this identifier. Besides [`Method::id`], these
    /// aliases are accepted: `"none"`, `"egyptian"`, `"umm_al_qura"`.
    pub fn from_id(id: &str) -> Option<Method> {
        match id {
            "none" => Some(Method::Custom),
            "egyptian" => Some(Method::Egypt),
            "umm_al_qura" => Some(Method::UmmAlQura),
            _ => Method::ALL.iter().copied().find(|m| m.id() == id),
        }
    }
}

/// Per-prayer minute adjustments: Fajr, sunrise, Dhuhr, Asr, Maghrib, Isha.
const fn adj(
    fajr: i16,
    sunrise: i16,
    dhuhr: i16,
    asr: i16,
    maghrib: i16,
    isha: i16,
) -> Adjustments {
    Adjustments {
        fajr,
        sunrise,
        dhuhr,
        asr,
        maghrib,
        isha,
    }
}

/// Fajr and Isha angles, the rest from [`BASE`].
const fn angles(fajr_angle: f64, isha: f64) -> MethodParams {
    MethodParams {
        fajr_angle,
        isha: IshaRule::Angle(isha),
        ..BASE
    }
}

impl MethodParams {
    /// A Fajr angle and an Isha rule, with Maghrib at sunset, no minute
    /// adjustments, no elevation dip, [`HighLatitudeRule::Automatic`] and
    /// the standard midnight.
    pub const fn new(fajr_angle: f64, isha: IshaRule) -> MethodParams {
        MethodParams {
            fajr_angle,
            isha,
            ..BASE
        }
    }

    /// The same parameters with the method's minute adjustments.
    const fn with(self, adjustments: Adjustments) -> MethodParams {
        MethodParams {
            adjustments,
            ..self
        }
    }
}

/// Fields shared by the methods.
const BASE: MethodParams = MethodParams {
    fajr_angle: 18.0,
    isha: IshaRule::Angle(17.0),
    maghrib: MaghribRule::Sunset,
    adjustments: Adjustments::ZERO,
    elevation: false,
    high_latitude: HighLatitudeRule::Automatic,
    midnight: MidnightMode::SunsetToFajr,
    seasonal: false,
};
