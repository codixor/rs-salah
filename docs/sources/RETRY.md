# Task 7a retry — browser pass over blocked authorities

This pass used headless Chromium (Playwright, local Chrome for Testing). Where it helped, the browser loaded the authority's page and the XHR/fetch calls the page itself makes were recorded. Those same endpoints were then called for other dates. All values below come from the authority's own pages, PDFs or APIs. Nothing was interpolated.

- Checked: 2026-12-01.
- "Observed" figures are measured against a low-precision solar model (about ±0.2° / ±1 min). The authority does not state them.
- Coordinates come from the authority where stated, otherwise from an approximate OSM city centre.

## tunisia — Ministry of Religious Affairs (وزارة الشؤون الدينية), Tunisia

- URLs:
  - https://www.affaires-religieuses.tn/ar (homepage widget)
  - https://www.affaires-religieuses.tn/getData/<city> (its only XHR; city 1 = تونس)
- Basis: **timetable-only**, today only. Still not enough to save.
  - In a real browser the page makes exactly one prayer call, `GET /getData/1`. The inline jQuery only ever calls `'/getData/'+id`, with no date parameter.
  - Sample response: `{"id":334,"T_fajr":"5:40","T_Dohr":"12:15","T_Asr":"14:45","T_Maghrib":"17:6","T_Isha":"18:35","ville_id":1,"date_priere":"30-NOVEMBRE"}`. The row id equals the day of the year (334 = 30 Nov), so this looks like a fixed day-of-year table. No sunrise is given.
- Tried, all without another day:
  - `?date_priere=15-JANVIER` and `?jour=` are ignored (today's row comes back).
  - `/getData/1/15-JANVIER`, `/getData/1/2026-01-15`, `/getData/1/15`, `/getAllData/1` and `/api/getData/1` all return 404.
  - The site search `/PubRecherches` for «إمساكية» / «مواقيت» found nothing.
  - The publications pages (`/pages/549356723` منشورات, `/pages/728251091` مطويات, `/pages/919070514` الأعياد والمناسبات) have no timetable or PDF.
  - Wayback CDX for `affaires-religieuses.tn/getData*` returned no captures (one query hit "Temporarily Offline").
- No method statement was found.
- Saved: none (1 day < 12).
- Next options: the ministry's yearly «رزنامة» is posted only as images on its Facebook page, which needs a login. Alternatively, sample `getData/1` once a day over time.

## algeria — Ministry of Religious Affairs and Waqfs (marw.dz)

- Basis: **not-found** (unreachable).
  - The first browser load of https://www.marw.dz/ stalled on "Loading". Every later attempt from Chromium and curl got `ERR_CONNECTION_TIMED_OUT` / curl 000 on marw.dz, www.marw.dz and marw.gov.dz, over both http and https.
  - This looks like geo-blocking or an outage, not an anti-bot page.
- Saved: none

## tehran — Institute of Geophysics, University of Tehran, Calendar Center (مرکز تقویم)

- URLs:
  - Page «اوقات شرعي مراکز استانها» → asset «اوقات شرعی مراکز استان ها برای سال 1405هجری شمسی»: https://calendar.ut.ac.ir/fa/اوقات-شرعي-مراکز-استانها (assetEntryId 7217366). It links one PDF per provincial centre.
  - Tehran PDF: https://calendar.ut.ac.ir/documents/2139738/7098005/Tehran1405.pdf/326ce4fc-cf06-a78d-9d40-e45af83612a4
- Basis: **timetable-only**.
  - The page's «مباني محاسبه اوقات شرعي» (calculation basis) is empty.
  - «استخراج اوقات شرعي» says to request times by email (calendar@ut.ac.ir).
  - The 1405 page states only: «مقام معظم رهبري موافقت فرمودند نظر اعضاي محترم شوراي مركز تقويم براي محاسبه اوقات شرعي مورد عمل قرار گيرد».
- PDF content:
  - One page per Persian month, 12 pages, headed «اوقات شرعی تهران در <month> سال 1405».
  - Columns: اذان صبح، طلوع آفتاب، اذان ظهر، غروب آفتاب، اذان مغرب، نیمه شب. There is **no Asr and no Isha column**.
  - Footer coordinates «مختصات در نظر گرفته شده برای تهران»: latitude 35/70 N, longitude 51/42 E. These were used as 35.70, 51.42.
- Observed:
  - Fajr at −17.7° on every sampled day
  - Maghrib adhan at −4.5° (sunset + about 18 min)
  - Sunrise and sunset at −0.8°
  - Dhuhr = transit (±0.5 min)
  - **Midnight (نیمه شب) = midpoint of sunset and the next day's Fajr.** Checked on consecutive days: 23:29, 23:27, 23:25, 23:22 and 23:20 match exactly, against 00:04 or later for sunset-to-sunrise.
  - No DST (UTC+3:30 all year)
- Date mapping: 1 Farvardin 1405 = 2026-03-21, checked against the PDF weekday «شنبه» = Saturday. Month lengths parsed: 31×6, 30×5, 29.
- Saved: tests/data/official/tehran.json, 24 days (1st and 15th of each Persian month, 2026-03-21 to 2027-03-06).
  - Fields: fajr, sunrise, dhuhr, maghrib, plus extra `sunset` and `midnight`.
  - `asr` is a placeholder: no Asr is published.
- A Qom1405.pdf from the same series also exists, but it is the University of Tehran's table, not Leva's, so it is not used for `jafari`.

## dubai — IACAD Dubai (دائرة الشؤون الإسلامية والعمل الخيري)

- URLs:
  - https://eservices.iacad.gov.ae/prayer-time (tabs: Day / Month / Ramadan Emsakiah)
  - The Month tab's own XHR: `GET https://api-crm.iacad.gov.ae/api//prayertime/getprayerfromlink?month=<m>&year=2026&cityid=1`
  - City list: `getallcitiesfromlink?countryId=1` (1 = Dubai City, 2 = Rural areas of Dubai, 3 = Hatta, …)
  - The www.iacad.gov.ae page returns only today (`/api/PublicApi/GeIntegrationResult`, integrationId 8).
- Basis: **timetable-only**. No angle statement was found on IACAD pages.
- Observed, Dubai City 2026:
  - Fajr −18.2° and Isha −18.1 to −18.3°, which fits **18.2°/18.2°**
  - Asr shadow factor 1.00–1.02 (Shafi)
  - Dhuhr = transit + 2–3 min
  - Sunrise at about −1.6° and Maghrib at about −1.5° (about 2–3 min precaution each side)
  - Isha − Maghrib stays 73–79 min, **also in Ramadan** (1447/9: 74 min). There is no fixed Ramadan interval.
- Saved: tests/data/official/dubai.json, 24 days (1st and 15th of each month of 2026, with `hijri`). Dubai centre 25.2048, 55.2708 is approximate, from OSM.

## emirates — General Authority of Islamic Affairs, Endowments and Zakat (Awqaf UAE)

- URLs:
  - https://www.awqaf.gov.ae/prayer-times
  - The page's XHR: `POST https://internationalprayertime.awqaf.gov.ae/api/v1/prayertimes` with body `{"start_date","end_date","official_id"}`. It sends the public `x-api-key` that the site ships to every visitor; the key is not recorded here.
  - Locations: `GET …/api/v1/location/emirates`. `official_id` 36 = «أبوظبي - أبوظبي».
- Basis: **timetable-only**.
  - The API's `meta_data.method` answers every field with «المواقيت الرسمية» ("official times"): fajer_angle, isha_angle, aser_madhhab, offset and altitude_effects. Coordinates are answered the same way. No angles are stated.
- Observed, Abu Dhabi 2026:
  - Fajr −18.2 to −18.3° and Isha −18.0 to −18.1°, which fits about 18.2°/18°
  - Asr factor 1.00 (Shafi)
  - Dhuhr = transit + 2–3 min
  - Sunrise at about −1.5°. Maghrib = API `sunset` (same minute), at about −1.5°.
  - imsak = Fajr − 10 min
  - Isha − Maghrib is 73–76 min in Ramadan too
  - The API also returns `mid_night` and `last_third`
- Saved: tests/data/official/emirates.json, 24 days (1st and 15th of each month of 2026). Extra fields: sunset, imsak, midnight, hijri_month. Abu Dhabi centre 24.4539, 54.3773 is approximate, from OSM.

## kuwait — Ministry of Awqaf and Islamic Affairs, Kuwait

- https://www.awqaf.gov.kw/ar loads in a browser but has no prayer-time widget, XHR or timetable link.
- https://www.islam.gov.kw/ fails with `ERR_NAME_NOT_RESOLVED`.
- Web search found only aggregators (al-adkar, almosaly, wikikuwait); these are not allowed.
- Basis: **not-found**. Saved: none.

## libya — General Authority of Awqaf and Islamic Affairs

- https://www.awqaf.gov.ly/ stays on the Cloudflare «Performing security verification» interstitial in headless Chromium, even after 30 s.
- Basis: **not-found**. Saved: none.

## palestine — Ministry of Awqaf and Religious Affairs

- https://www.awqaf.ps/ redirects to `/login` («نظام إدارة الوقف», a waqf document system). It has no public prayer times.
- The Gaza site palwakf.ps, already noted in A.md, has only a one-day widget with a stale clock offset.
- Web search returned only aggregators.
- Basis: **not-found**. Saved: none.

## jafari — Leva Research Institute, Qum

- leva.ir and www.leva.ir do not resolve (curl exit 6, DNS) from here.
- No authority page stating the angles or the midnight rule was reachable.
- Third-party descriptions say "Leva 16° Fajr / 4° Maghrib / 14° Isha" (intime.ir, bultannews). They are not authority material and are not recorded as stated.
- Basis: **not-found**. Saved: none.
- Related authority evidence: the University of Tehran table (see `tehran`) uses midnight = midpoint of sunset and the next Fajr.

## uoif — Musulmans de France (formerly UOIF)

- URLs: Wayback captures of the authority's own page https://www.musulmansdefrance.fr/horaires-de-prieres/ and `/horaires-de-prieres/horaire-de-priere/` (2019).
  - The page used a "wphoraire" widget with 111 cities, default **Paris** (option 88), and a server-rendered table «Aujourd’hui le <date>».
  - Captures after November 2019 no longer contain the widget; 2020 used an iframe to horaires.musulmansdefrance.fr, which has no captures. The current domain is a casino site.
- Basis: **timetable-only**, but only 10 distinct dates, 2019-05-15 to 2019-09-19. Snapshots used:
  - 20190515155324, 20190531000418, 20190721070506, 20190725164828
  - 20190815190727, 20190817124239, 20190818073751, 20190831173445
  - 20190915153318, 20190919024319
- Observed (Paris 48.8566, 2.3522, CEST):
  - Fajr −12.4 to −12.9° and Isha −12.4 to −13.0°, consistent with the reported "12°" UOIF rule plus a small precaution
  - Asr factor 1.00–1.01 (Shafi)
  - Maghrib at about −1.3° (about 1–2 min after sunset)
  - **Dhuhr is shown 1 h early** (transit + 5 min − 60 min): the widget did not apply DST to Dhuhr. Exclude Dhuhr.
- Saved: **none** (10 < 12 days, and all from 5 months of 2019). The rows are here for reference:

| date | fajr | sunrise | dhuhr* | asr | maghrib | isha |
|---|---|---|---|---|---|---|
| 2019-05-15 | 04:37 | 06:10 | 12:52 | 17:55 | 21:28 | 22:58 |
| 2019-05-31 | 04:11 | 05:53 | 12:53 | 18:03 | 21:47 | 23:26 |
| 2019-07-21 | 04:31 | 06:09 | 13:02 | 18:08 | 21:47 | 23:21 |
| 2019-07-25 | 04:38 | 06:14 | 13:02 | 18:07 | 21:43 | 23:14 |
| 2019-08-15 | 05:18 | 06:42 | 13:00 | 17:53 | 21:10 | 22:31 |
| 2019-08-17 | 05:22 | 06:45 | 13:00 | 17:51 | 21:07 | 22:27 |
| 2019-08-18 | 05:23 | 06:46 | 13:00 | 17:50 | 21:05 | 22:24 |
| 2019-08-31 | 05:47 | 07:05 | 12:56 | 17:35 | 20:39 | 21:54 |
| 2019-09-15 | 06:11 | 07:26 | 12:51 | 17:15 | 20:08 | 21:20 |
| 2019-09-19 | 06:18 | 07:32 | 12:50 | 17:09 | 20:00 | 21:10 |

\* Dhuhr is shown one hour early, as noted above.

## mississauga — ISNA Canada, Islamic Centre of Canada (ICC), Mississauga

- URLs:
  - "See prayer times" widget on https://www.isnacanada.com/our-spaces/jami-masjid/
  - Its XHR: `POST https://www.isnacanada.com/wp-admin/admin-ajax.php` with `action=isna_ajax_prayer_info&location=1235&date=<JS Date string>`. Location 1235 = "Islamic Centre of Canada (ICC)" and 1239 = "Jami Masjid", both timezone America/Toronto.
  - The response has `*_athan` (adhan) and plain (iqamah) times. Only the adhan times are saved.
  - The old /prayer-times/ URL is now a 404.
- Basis: **timetable-only**: a manually entered table. 2026-01-01..03 return «No data was entered for this date».
- Observed (Mississauga centre 43.589, −79.6441, approximate):
  - Fajr −15.2 to −17.6° and Isha −11.3 to −16.4°, varying by season. **No single angle fits**; the table is probably compiled or adjusted by hand.
  - Asr factor 1.00 (Shafi)
  - Dhuhr = transit + about 5 min
  - Maghrib at about −1.3 to −1.5° (sunset + about 3–5 min)
  - Sunrise at about −0.8°
  - On 2026-11-01, the day DST ended, the table still shows daylight-time values.
- Saved: tests/data/official/mississauga.json, 24 days (1st and 15th of each month of 2026; 2026-01-04 replaces 01-01, and 2026-11-02 replaces 11-01).
