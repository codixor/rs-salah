use super::{CalendarError, Eid, HijriCalendar, HijriDate};
use std::fmt;

/// A community's convention for the Prophet's birthday in Rabi al-Awwal.
/// Select this independently of location and month-start authority.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MawlidDate {
    /// 12 Rabi al-Awwal.
    Twelfth,
    /// 17 Rabi al-Awwal.
    Seventeenth,
}

/// Recurring religious calendar dates. Communities differ in what they observe.
/// Civil days off and substitute holidays require a separate local notice.
///
/// Night observances begin at sunset before the returned Gregorian daytime.
/// For pilgrimage dates in Mecca use the Saudi authority.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Observance {
    /// 1 Muharram.
    NewYear,
    /// 9 Muharram.
    Tasua,
    /// 10 Muharram.
    Ashura,
    /// The selected commemoration of the Prophet's birth.
    Mawlid(MawlidDate),
    /// The conventional commemoration on 27 Rajab.
    IsraMiraj,
    /// The night associated with 15 Sha'ban.
    MidShaban,
    /// First daytime of fasting.
    RamadanStart,
    /// Commemorated on 17 Ramadan in some communities.
    NuzulQuran,
    /// The conventional 27th-night observance. The exact night of Laylat
    /// al-Qadr is unknown and is sought during the last ten nights.
    RamadanNight27,
    /// First daytime of one of the two Eids.
    Eid(Eid),
    /// 8 Dhu al-Hijjah.
    Tarwiyah,
    /// 9 Dhu al-Hijjah according to the selected authority.
    Arafah,
    /// 11 Dhu al-Hijjah.
    TashriqFirst,
    /// 12 Dhu al-Hijjah.
    TashriqSecond,
    /// 13 Dhu al-Hijjah.
    TashriqThird,
}

impl Observance {
    /// Iterate in Hijri calendar order. Pass `None` to omit Mawlid.
    pub fn annual(mawlid: Option<MawlidDate>) -> impl Iterator<Item = Self> {
        [
            Some(Self::NewYear),
            Some(Self::Tasua),
            Some(Self::Ashura),
            mawlid.map(Self::Mawlid),
            Some(Self::IsraMiraj),
            Some(Self::MidShaban),
            Some(Self::RamadanStart),
            Some(Self::NuzulQuran),
            Some(Self::RamadanNight27),
            Some(Self::Eid(Eid::Fitr)),
            Some(Self::Tarwiyah),
            Some(Self::Arafah),
            Some(Self::Eid(Eid::Adha)),
            Some(Self::TashriqFirst),
            Some(Self::TashriqSecond),
            Some(Self::TashriqThird),
        ]
        .into_iter()
        .flatten()
    }

    /// One-based Hijri month and day under the selected convention.
    #[must_use]
    pub const fn month_day(self) -> (u8, u8) {
        match self {
            Self::NewYear => (1, 1),
            Self::Tasua => (1, 9),
            Self::Ashura => (1, 10),
            Self::Mawlid(MawlidDate::Twelfth) => (3, 12),
            Self::Mawlid(MawlidDate::Seventeenth) => (3, 17),
            Self::IsraMiraj => (7, 27),
            Self::MidShaban => (8, 15),
            Self::RamadanStart => (9, 1),
            Self::NuzulQuran => (9, 17),
            Self::RamadanNight27 => (9, 27),
            Self::Eid(Eid::Fitr) => (10, 1),
            Self::Tarwiyah => (12, 8),
            Self::Arafah => (12, 9),
            Self::Eid(Eid::Adha) => (12, 10),
            Self::TashriqFirst => (12, 11),
            Self::TashriqSecond => (12, 12),
            Self::TashriqThird => (12, 13),
        }
    }
}

impl fmt::Display for Observance {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NewYear => "Islamic New Year",
            Self::Tasua => "Tasu'a",
            Self::Ashura => "Ashura",
            Self::Mawlid(_) => "Mawlid (Prophet Muhammad's birthday)",
            Self::IsraMiraj => "Isra and Mi'raj",
            Self::MidShaban => "Mid-Sha'ban",
            Self::RamadanStart => "First day of Ramadan",
            Self::NuzulQuran => "Nuzul al-Quran (17 Ramadan observance)",
            Self::RamadanNight27 => "27th night of Ramadan (possible Laylat al-Qadr)",
            Self::Eid(Eid::Fitr) => "Eid al-Fitr",
            Self::Tarwiyah => "Day of Tarwiyah",
            Self::Arafah => "Day of Arafah",
            Self::Eid(Eid::Adha) => "Eid al-Adha",
            Self::TashriqFirst => "First day of Tashriq",
            Self::TashriqSecond => "Second day of Tashriq",
            Self::TashriqThird => "Third day of Tashriq",
        })
    }
}

impl HijriCalendar {
    /// Resolve an observance using this calendar's month starts and evidence.
    /// An announced month establishes the date under the chosen convention.
    /// It does not establish whether a government grants leave.
    pub fn observance(&self, year: i16, event: Observance) -> Result<HijriDate<'_>, CalendarError> {
        let (month, day) = event.month_day();
        self.gregorian(year, month, day)
    }
}

impl HijriDate<'_> {
    /// Identify the observance on this date, if any. Use a date from
    /// [HijriCalendar::at] for automatic local sunset rollover.
    #[must_use]
    pub fn observance(self, mawlid: Option<MawlidDate>) -> Option<Observance> {
        Observance::annual(mawlid).find(|event| event.month_day() == (self.month, self.day))
    }
}
