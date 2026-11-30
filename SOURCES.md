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
| moonsighting | Moonsighting Committee Worldwide (moonsighting.com) | S. K. Shaukat (founder), §11.0 "Functions of latitude and seasons for Fajr and Isha" (text: gist.github.com/z3bi/638c76b69582d4f3bf89); moonsighting.com/how-we.html; timetables moonsighting.com/pray.php (praytable.php, London and Karachi 2026, methods 0–2) | 2026-11-30 | Fajr: 75 + k/55·\|lat\| min before sunrise, k = 28.65, 19.44, 32.74, 48.1; Isha general: 75 + k/55·\|lat\| after sunset, k = 25.6, 2.05, −9.21, 6.14; ≤ 55°: bounded by 18°; > 55°: by 1/7 of the night at the true latitude (the text's slide to 60° above 60° is not in the committee's timetables: Reykjavik and Fairbanks 2026 match the true-latitude rule all year). Dhuhr +5 min, Maghrib +3 min. Isha ahmer: 62 + k/55·\|lat\|, k = 17.48, −7.18, 5.09, 19.44; abyad: 75 + k, k = 25.61, 7.13, 36.86, 81.8 | stated (Fajr, general, rules, +5/+3); fitted (ahmer: max 0.60, median 0.23 min; abyad: max 0.63, median 0.25 min, over 730 timetable days); high-latitude rule checked on 2,920 timetable days (8 cities, 24.9–64.8° N) |

`custom` starts from the MWL values and has no source of its own.
