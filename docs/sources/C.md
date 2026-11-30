# Group C — official sources (task 7a)

Checked 2026-12-01. Timetable files: `tests/data/official/<id>.json` (start/adhan times only; jama'ah/iqamah omitted; days 1/8/15/22 of each month unless noted).

## isna
- Authority: Islamic Society of North America — calculation guidance issued by its Fiqh Council of North America (FCNA), USA/Canada.
- URL: https://fiqhcouncil.org/the-suggested-calculation-method-for-fajr-and-isha/ (isna.net has no method page; isnacanada.com returns HTTP 403).
- Date checked: 2026-12-01. Basis: **stated**.
- Fajr 15°, Isha 15° (USA); Canada 13°/13°. Quote: "The Fiqh Council of North America suggests using 15° for both Fajr and Isha in the USA and using 13° for both Fajr and Isha in Canada, throughout the year." Also: the 15° method "corresponds to 'Islamic Society of North America' in most prayer apps." Decided at the FCNA General Body Meeting, Dallas, October 27-29, 2017.
- Maghrib, Asr, per-prayer minutes, high-latitude rule, elevation: not stated. FCNA adds that people who can observe the sky "should consider delaying the start of Fajr/Isha prayer by a few minutes".
- Note: an older FCNA statement (2011) gave 17.5° Fajr / 15° Isha for fixed-angle users; superseded by the 2017 ruling.
- No timetable saved (no ISNA-published timetable).

## windsor
- Authority: Windsor Islamic Association (Windsor Mosque), Windsor, Ontario, Canada.
- URL: https://windsorislamicassociation.com/prayer-times → PDF "WIA 2026 Prayer Times - Final.pdf" (https://img1.wsimg.com/blobby/go/8b570a7a-3656-4ee1-9278-1f6659529427/WIA%202026%20Prayer%20Times%20-%20Final.pdf).
- Date checked: 2026-12-01. Basis: **timetable-only** (no angles stated).
- Saved 48 days (`windsor.json`). PDF uses 12-hour times without AM/PM, converted per column. The 1-Feb row is a duplicate of 1-Jan (wrong weekday) and was skipped; 2-Feb used instead. Asr basis not stated (values fit 1 shadow).

## calgary
- Authority: Islamic Information Society of Calgary (IISC), Calgary, Alberta.
- URL: https://iqamah.ca/ (data file https://iqamah.ca/salahschedule.js, header: source `Salah_Times2026.xlsx`, generated 2026-10-02).
- Date checked: 2026-12-01. Basis: **timetable-only**.
- Saved 48 days (`calgary.json`). Observations: every row has fajr = sunrise − 90 min and isha = maghrib + 90 min; times appear to be on UTC−6 all year (winter values +1 h vs MST). Asr basis not stated.

## london
- Authority: East London Mosque (London Unified Prayer Timetable), London, UK.
- URL: https://www.eastlondonmosque.org.uk/prayer-times ; 2026 timetable PDF https://www.eastlondonmosque.org.uk/Handlers/Download.ashx?IDMF=0a9e5418-6204-4d81-a374-9b7836148e2d ; method page https://www.eastlondonmosque.org.uk/prayer-times-and-calendar-explained
- Date checked: 2026-12-01. Basis: **stated** (rules, no angles).
- Stated (method page): "The daybreak time is based on the work of Hizbul Ulama" (no angle); sunrise from HMNAO "with 3 minutes taken off for safety to allow coverage of the whole M25 region"; Zuhr from HMNAO "with 5 minutes added"; Asr "one shadow length (non-Hanafi), or two shadow lengths (Hanafi) – known as Mithl 1 and Mithl 2" from HMNAO; Maghrib = HMNAO sunset "with 3 minutes added for safety"; Isha "based on the work of Hizbul Ulama" (no angle). High-latitude rule and elevation: not stated.
- Saved 48 days (`london.json`), Asr = Mithl 1 column (asr "shafi").

## birmingham
- Authority: Birmingham Central Mosque, 180 Belgrave Middleway, Birmingham, UK.
- URL: https://centralmosque.org.uk/timetable (month tables loaded by the site's timetable widget).
- Date checked: 2026-12-01. Basis: **timetable-only**.
- Saved 48 days (`birmingham.json`), "Begins" columns. Asr marked hanafi (inferred from magnitude, e.g. 1 Jan 14:18; not stated).

## toulouse
- Authority: Mosquée du Mirail (ACCIF), Toulouse, France.
- URL: https://www.mosquee-mirail-toulouse.fr/horaires-de-prieres-toulouse-et-environs/ ; PDF https://www.mosquee-mirail-toulouse.fr/wp-content/uploads/calendrier-2026.pdf
- Date checked: 2026-12-01. Basis: **stated**.
- Stated on the mosque site: "En pratique, dans les pays situés en “zone normale” c’est 15° qui correspond à l’observation ; cette dernière méthode est appelée “North America” … C’est donc cette dernière que nous avons choisie" (after discussing 19° and UOIF 12°). "Nous avons rajouté aux heures de prières du Magrib (coucher du soleil) cinq minutes". So Fajr 15°, Isha 15°, Maghrib = sunset + 5 min. Asr, high-latitude, elevation: not stated.
- Saved 48 days (`toulouse.json`). PDF text extraction scrambled the row order; rows were rebuilt by smoothness — spot-check against the PDF before relying on single minutes.

## lyon
- Authority: Grande Mosquée de Lyon, 69008 Lyon, France.
- URL: mosque site http://mosquee-lyon.org/ embeds its Mawaqit timetable https://mawaqit.net/fr/w/grande-mosquee-de-lyon-lyon-69008-france?showOnly5PrayerTimes=0 (calendar managed by the mosque).
- Date checked: 2026-12-01. Basis: **timetable-only**.
- Saved 48 days (`lyon.json`) from the page's year calendar (year-agnostic 366-day template applied to 2026; DST included). Asr basis not stated.

## munchen
- Authority: Islamisches Zentrum München e.V., Wallnerstr. 1-5, München, Germany.
- URL: https://www.islamisches-zentrum-muenchen.de/links-downloads/ (monthly PDFs, e.g. /wp-content/uploads/2026/01/01-januar-2026.pdf).
- Date checked: 2026-12-01. Basis: **timetable-only**.
- Saved 40 days (`munchen.json`), 10 months; June and July PDFs linked but return HTTP 404. Method and Asr basis not stated.

## rotterdam
- Authority: Stichting Moskee Essalam, Vredesplein 7, Rotterdam, Netherlands (page widget credited to hissa.nl).
- URL: https://www.essalamrotterdam.nl/gebedstijden/
- Date checked: 2026-12-01. Basis: **timetable-only**.
- Saved 30 consecutive days 2026-11-30..2026-12-29 (`rotterdam.json`) — the page only publishes a rolling month, so not spread over a year. Asr basis not stated.

## dordrecht
- Authority: Moskee Arrahmaan, Kasperspad 81, Dordrecht, Netherlands.
- URL: mosque site https://moskeedordrecht.nl/ embeds https://mawaqit.net/en/w/arrahmaan-dordrecht
- Date checked: 2026-12-01. Basis: **timetable-only**.
- Saved 48 days (`dordrecht.json`) from the page's year calendar (year-agnostic template). Asr basis not stated.

## eindhoven
- Authority: Moskee Anwar-e-Madinah, Eindhoven, Netherlands (timetable compiled by RHCN).
- URL: https://anwar-e-madinah.nl/wp-content/uploads/2026/02/Eindhoven_va_2026_site_Deel1.pdf (… Deel12, one per month).
- Date checked: 2026-12-01. Basis: **timetable-only** (no angles).
- Stated in the PDF footer: Magrib includes 3 minutes safety; read Fadjr, Zohr, Asr, Isha about 2 minutes later. Hanafi Asr table.
- Saved 48 days (`eindhoven.json`); Zawal column omitted.

## paris
- Authority: Grande Mosquée de Paris, 2 bis place du Puits-de-l'Ermite, 75005 Paris, France.
- URL: https://www.grandemosqueedeparis.fr/horaire-des-prieres-paris (monthly image "HEURES PRIERE - PARIS - GMP - NOVEMBRE 2026.jpg", https://static.wixstatic.com/media/fb33fe_4ce1f951fbe74b659543de9b69db2d24~mv2.jpg).
- Date checked: 2026-12-01. Basis: **timetable-only** (title "Heures des Prières de Paris et ses Banlieues 2026 – 1448"; no angles stated).
- Saved 30 consecutive days, November 2026 (`paris.json`), read from the image. Only the current month is published, so not spread over a year. Asr basis not stated.

## aachen
- Authority: Islamisches Zentrum Aachen (Bilal Moschee) e.V., Aachen, Germany.
- URL: https://izaachen.de/ (prayer widget data https://izaachen.de/api/prayer-times/data.json).
- Date checked: 2026-12-01. Basis: **stated** (in the mosque's data file).
- Stated fields: `"calculator":"Diyanet"`, `"fadjr_angle":"18°"`, `"ishaa_angle":"17°"`, `"calc_method":"Astronomical third of night"` (high-latitude rule), lat 50.77664 / lon 6.08342. Asr, Maghrib offset, elevation: not stated.
- Saved 48 days (`aachen.json`).

## blackburn
- Authority: Jaame Masjid (Islamic Cultural Centre), Cumberland Street, Blackburn BB1 1JP, UK (Blackburn's central mosque).
- URL: https://www.jaamemasjid.org/prayer-timings/ (monthly images, e.g. https://www.jaamemasjid.org/wp-content/uploads/2016/05/January.jpg titled "JANUARY 2026").
- Date checked: 2026-12-01. Basis: **timetable-only** (no method stated; image notes only "Makrooh time starts approximately 15 minutes before Maghrib").
- Saved 16 days (`blackburn.json`): days 1/8/15/22 of January, April, July, October, read from the images. Fajr = "Start" column (a separate "Sehri End" column is 10 min earlier); Maghrib = the single Maghrib column (labelled Jamaat). Asr inferred Hanafi from magnitude.
- No Lancashire Council of Mosques timetable found online.

## potsdam
- Authority: Verein der Muslime in Potsdam e.V. (Al-Faruk Moschee), Am Kanal 61, Potsdam, Germany.
- URL: mosque site http://www.islam-potsdam.de/ links its Mawaqit page https://mawaqit.net/de/verein-der-muslime-in-potsdam-e-v-potsdam-14467-germany
- Date checked: 2026-12-01. Basis: **timetable-only**.
- Saved 48 days (`potsdam.json`) from the Mawaqit year calendar (year-agnostic template).

## nurnberg
- Authority: A.I.K.F. e.V. mosque, Nürnberg 90459, Germany (site http://www.aikf.com per page data).
- URL: https://mawaqit.net/en/a-i-k-f-e-v-nurnberg-90459-germany-1
- Date checked: 2026-12-01. Basis: **timetable-only**.
- Saved 48 days (`nurnberg.json`) from the Mawaqit year calendar. IHSAN Moschee (https://www.if-n.de/) shows no downloadable calendar.

## montreal
- Authority: Mosquée Al-Salam (مسجد السلام), Montréal, Québec (site https://www.salam-mosque.org/).
- URL: https://mawaqit.net/en/alsalam-mtl
- Date checked: 2026-12-01. Basis: **timetable-only**. No Montréal council (e.g. CMQ, CCMM) method statement found.
- Saved 48 days (`montreal.json`) from the Mawaqit year calendar.

## orleans
- Authority: Mosquée An-Nasr (مسجد النصر), 45 rue de Condorcet, 45100 Orléans, France.
- URL: https://mawaqit.net/en/mosquee-annasr-orleans . The Grande Mosquée Annour (https://mosquee-orleans-sud.com/horaires-de-prieres) only shows the current week (30/11–06/12), so it was not used.
- Date checked: 2026-12-01. Basis: **timetable-only**.
- Saved 48 days (`orleans.json`). Observed: isha = maghrib + 90 min on every saved day; dhuhr is a fixed 13:30/14:30 (not an astronomical start) — exclude dhuhr from tests.

## mississauga
- Authority: ISNA Canada / Islamic Centre of Canada, 2200 South Sheridan Way, Mississauga, Ontario.
- Tried: https://isnacanada.com/ and /prayer-times/ (HTTP 403 to scripted and fetch clients); web search found only aggregators (Masjidbox, Masjidway, Halal-Hub, Pillars) showing daily or calculated times, which are not allowed.
- Date checked: 2026-12-01. Basis: **not-found**. Method guidance for Canada from FCNA (see `isna`): 13°/13°.

## uoif
- Authority: Musulmans de France (formerly UOIF).
- Tried: https://www.musulmansdefrance.fr/ — the domain now serves an unrelated casino site (page `/horaires-de-prieres2` titled "Casinozer"); Wayback Machine CDX was offline ("Temporarily Offline"); searches found only third-party descriptions of the "UOIF 12°" method.
- Date checked: 2026-12-01. Basis: **not-found** (no authority-published statement or timetable reachable). Indirect: the Toulouse Mirail mosque page (see `toulouse`) mentions "12°, comme l’UOIF" — a third-party mention, not the authority.
