# Method sources

Each calculation method in `src/method.rs` cites the authority's own published
material: a statement of the angles or intervals, or an official timetable that
the values were fitted to. Aggregator sites and other libraries are not sources.

Basis: `stated` means the authority states the value; `fitted` means the angles
and minute offsets were fitted by least squares to the authority's official
timetable on rs-salah's own engine, with the residual recorded.

| id | Authority | Source (URL or document) | Checked | Values | Basis |
|----|-----------|--------------------------|---------|--------|-------|
| mwl | Muslim World League | pending | — | Fajr 18°, Isha 17° | pending |
| egypt | Egyptian General Authority of Survey | pending | — | Fajr 19.5°, Isha 17.5° | pending |
| karachi | University of Islamic Sciences, Karachi | pending | — | Fajr 18°, Isha 18° | pending |
| isna | Islamic Society of North America | pending | — | Fajr 15°, Isha 15° | pending |
| umm_al_qura | Umm al-Qura University, Makkah | pending | — | Fajr 18.5°, Isha 90 min after Maghrib (120 in Ramadan) | pending |

`custom` starts from the MWL values and has no source of its own.
