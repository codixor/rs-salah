# Group A — official method sources

Checked 2026-12-01 (research task 7a). Only authority-published material is cited.

## makkah — Umm al-Qura (Saudi Arabia)

- Authority: Umm Al-Qura Calendar, run by King Abdulaziz City for Science and Technology (KACST), Saudi Arabia. Site: https://www.ummulqura.org.sa/en/prayer-times. The site gets its data from the KACST API `https://umqserv.kacst.gov.sa/api/v1/Prayer/GetPrayerByYear` (endpoint named in the site's own JS bundle).
- Checked: 2026-12-01
- Basis: **timetable-only**. The official site does not publish the angles or intervals. Its FAQ only says: "The displayed prayer times are based on astronomical calculations according to Umm Al-Qura calendar standards used in Saudi Arabia." (https://www.ummulqura.org.sa/assets/i18n/en.json, PRAYER_TIMES.FAQ.ITEMS.DATA_SOURCE)
- Observed in the official 2026 Makkah timetable (365 days, city id 1002 at 21.426666, 39.831666, UTC+3). These are measured from the timetable, not stated by the authority:
  - Isha = Maghrib + 90 min on all 335 non-Ramadan days, and Maghrib + **120 min** on all 30 days of Ramadan 1447 (2026-02-18 to 2026-03-19). Example: 2026-02-17 Maghrib 18:20 / Isha 19:50; 2026-02-18 Maghrib 18:20 / Isha 20:20; 2026-03-20 back to 18:32 / 20:02.
  - Fajr depression back-computed with a low-precision solar model: about 18.2–18.6°, which fits 18.5°.
  - Asr matches a shadow factor of 1.00 (Shafi).
  - The API also returns `eid` (Eid prayer time) and a `rabita` block (`fajrExactRabita`, `ishaExactRabita`). For Makkah the `rabita` values equal the Umm al-Qura times.
- Saved: tests/data/official/makkah.json (26 days, 2026, including 4 Ramadan days)

## mwl — Muslim World League (Makkah)

- Authority: Islamic Fiqh Academy (المجمع الفقهي الإسلامي) of the Muslim World League (رابطة العالم الإسلامي), Makkah
- Document: *قرارات المجمع الفقهي الإسلامي للرابطة*, vol. 1, p. 46, Decision No. 46 (6/9) «بشأن مواقيت الصلاة والصيام في البلاد ذات الدرجات العالية». It was issued at the 9th session, held from 12 to 19 Rajab 1406 AH (March 1986) at MWL headquarters in Makkah. The MWL's published resolutions volume is reproduced at https://ketabonline.com/ar/books/24407/read?part=1&page=47 (the MWL site has no page for the decision itself). A later clarification from the 21st session (2012), on the official MWL Fiqh Academy site at https://ar.themwl.org/node/48, confirms the 5th, 9th and 19th session decisions.
- Checked: 2026-12-01
- Basis: **stated**
- Stated values, quoted from Decision 46 (6/9):
  - Fajr 18°: «الفجر: … ويوافق الزاوية (18) درجة تحت الأفق الشرقي»
  - Sunrise refraction: «الشروق: … ويقدر بزاوية تبلغ (50) دقيقة زاوية تحت الأفق»
  - Dhuhr: «عبور مركز قرص الشمس لدائرة الزوال»
  - Asr shadow factor 1 (Shafi): «ظل الشيء مساويًا لطوله مضافًا إليه في الزوال»
  - Maghrib at sunset: «اختفاء كامل قرص الشمس تحت الأفق الغربي، وتقدر زاويته بـ(50) دقيقة زاوية»
  - Isha 17°: «العشاء: ويوافق غياب الشفق الأحمر حيث تقع الشمس على زاوية قدرها (17) تحت الأفق الغربي»
  - Precaution minutes (تمكين): «يكتفي بإضافة دقيقتين زمنيتين على كل من أوقات الظهر والعصر والمغرب والعشاء وإنقاص دقيقتين زمنيتين من كل من وقتي الفجر والشروق». That is Dhuhr, Asr, Maghrib and Isha +2 min; Fajr and Sunrise −2 min.
  - High latitudes, three zones:
    - 45–48°: normal times
    - 48–66°: Isha and Fajr by proportional night against latitude 45° («بالقياس النسبي على نظيريهما… ويقترح مجلس المجمع خط (45) درجة»)
    - Above 66°: all times by time-analogy to latitude 45° («تقدر جميع الأوقات بالقياس الزمني على نظائرها في خط عرض (45) درجة»)
  - Elevation: not mentioned
- Timetable: none published by the MWL, so no JSON was saved.

## egypt — Egyptian General Authority of Survey / Dar al-Ifta

- Authority: Egyptian General Authority of Survey (الهيئة المصرية العامة للمساحة), General Directorate of Geodesy and Computation, Cairo. The method is endorsed by Dar al-Ifta al-Misriyyah.
- URLs:
  - Timetable: https://www.esa.gov.eg/praytimes.aspx and https://www.esa.gov.eg/monthlymwaket.aspx
  - Fatwa: Dar al-Ifta fatwa «فتوى دار الإفتاء المصرية في توقيت الفجر» (No. 4021, Shawki Allam, 20 March 2017), https://www.dar-alifta.org/ar/fatwa/details/13816
- Checked: 2026-12-01
- Basis: **stated**. Angles are stated in the Dar al-Ifta fatwa, which quotes the Survey Authority, and the Survey Authority also publishes a timetable.
  - Fajr 19.5°: «وهو عند زاوية انخفاض الشمس تحت الأفق الشرقي بمقدار 19.5°»
  - The Survey Authority method, as quoted in the fatwa: Isha «30ﹶ: 17° درجة تحت الأفق الغربي» (17.5°) and Fajr «30ﹶ: 19° درجة تحت الأفق الشرقي» (19.5°)
  - ESA's own page says only that «الإدارة العامة للجيودسيا والحساب بالهيئة المصرية العامة مسئولية حساب مواقيت الصلاة الخمس يومياً بالإضافة إلى صلاة العيدين وصلاة الضحى». It gives no angles.
  - Asr, Maghrib, minute adjustments and elevation: not stated in either source.
- Observed in the official ESA Cairo timetable for 2026 (Africa/Cairo, including DST), measured rather than stated: Fajr about 19.4–19.7° and Isha about 17.4–17.6° (fits 19.5°/17.5°), Asr shadow factor 1.00 (Shafi).
- Saved: tests/data/official/egypt.json (24 days, 1st and 15th of each month of 2026, city القاهرة). The ESA page gives no coordinates; Cairo centre 30.0444, 31.2357 is from OSM.

## karachi — University of Islamic Sciences, Karachi

- Authority: Jamia Uloom Islamia Allama Muhammad Yusuf Banuri Town (جامعہ علوم اسلامیہ علامہ بنوری ٹاؤن, "University of Islamic Sciences"), Karachi, Pakistan
- URLs:
  - Prayer-time page: https://www.banuri.edu.pk/namaz-times. The method selector lists «جامعہ علوم اسلامیہ بنوری ٹاؤن» as method 1 (default) and «حنفی» as the default Asr.
  - Permanent timetable PDF: «دائمی نقشہ اوقات نماز، سحر و افطار برائے کراچی و مضافات», compiled by Prof. Abdul Latif bin Abdul Aziz and certified by the Jamia, https://cdn.banuri.edu.pk/banuri-panel/cdn/pdf/2020/04/20200427120241_2430.pdf. It is a scanned image PDF and could not be text-extracted here.
- Checked: 2026-12-01
- Basis: **timetable-only**. The site does not state the angles in text.
- Observed in the official Karachi table (method 1, Hanafi), measured rather than stated:
  - Fajr about 17.9–18.2° and Isha about 17.8–18.0°, which fits 18°/18°
  - Asr shadow factor 2.0 (Hanafi is the authority's default; Shafi is selectable)
  - Maghrib = the «غروب» (sunset) column
  - Dhuhr = the «زوال» column (solar transit, no offset)
- Saved: tests/data/official/karachi.json (24 days)
  - The table is a permanent one with no year, so its dates were assigned to 2026.
  - Karachi centre 24.8607, 67.0011 is from OSM.
  - Site quirk: the `month` query value appears shifted by one month. Each saved month was checked against the month label the page printed.

## morocco — Ministry of Habous and Islamic Affairs (Morocco)

- Authority: وزارة الأوقاف والشؤون الإسلامية, Kingdom of Morocco
- URLs:
  - Homepage prayer widget: https://www.habous.gov.ma/ (the site is "en maintenance"). The widget is labelled «مواقيت الصلاة حسب التوقيت الرسمي للمملكة المغربية (GMT)».
  - Data files: https://www.habous.gov.ma/data/horaires-2026-10.js and https://www.habous.gov.ma/data/horaires-2026-11.js. These cover all ministry cities, Rabat = code 1.
  - The old monthly pages (`/prieres/horaire_hijri_2.php?ville=N`) now return 404.
- Checked: 2026-12-01
- Basis: **timetable-only**. No angle or offset statement was found on the ministry site.
- Observed (measured, not stated), Rabat, Oct–Nov 2026, clock = UTC+0:
  - Fajr about 19.0–19.2° and Isha about 16.9–17.1°, which fits 19°/17°
  - Asr shadow factor 1.00 (Maliki/Shafi)
  - Sunrise at about −1.4° solar altitude and Maghrib at about −1.6/−1.7°. Both are lower than the −0.83° geometric sunrise/sunset, which suggests a few minutes of precaution (sunrise earlier, Maghrib later) or a dip/elevation term.
- Also observed: Dhuhr = solar transit + about 5 min (+4.7 to +5.0).
- Saved: tests/data/official/morocco.json (12 days, Oct–Nov 2026 only; the ministry publishes only the last two months, and other months return 404). Rabat centre 34.0209, −6.8416 is from OSM. Timezone is stored as Etc/UTC because the ministry labels and computes times in GMT.

## azrou — Azrou (Morocco)

- Authority: same Ministry of Habous timetable, city «آزرو» (code 103) in https://www.habous.gov.ma/data/horaires-2026-11.js
- Checked: 2026-12-01
- Basis: **timetable-only**. The ministry publishes Azrou as its own city row; no separate method statement was found.
- Observed (measured, not stated), clock UTC+0:
  - Fajr about 19.1° and Isha about 17.0° (same as Rabat)
  - Asr shadow factor 1.00
  - Sunrise at about −2.3° and Maghrib at about −2.4° solar altitude, roughly 3–4 min more than Rabat. This fits a horizon-dip/elevation correction for Azrou's altitude (about 1250 m). Elevation is the likely reason a distinct "azrou" method exists.
- Saved: tests/data/official/azrou.json (12 days, Oct–Nov 2026). Azrou centre 33.4342, −5.2211 is from OSM.

## jordan — Ministry of Awqaf (Jordan)

- Authority: Ministry of Awqaf, Islamic Affairs and Holy Places (وزارة الأوقاف والشؤون والمقدسات الإسلامية), Jordan
- URL: https://www.awqaf.gov.jo/ar/Pages/PrayerTime. Region 1 is «عمان، البلقاء، الزرقاء، مادبا»; there are 16 regions, including القدس (code 33).
- Checked: 2026-12-01
- Basis: **timetable-only**. No angle statement was found on the ministry site.
- Observed (measured, not stated), Amman:
  - Fajr about 18.0–18.1° and Isha about 18.0–18.1°, which fits 18°/18°
  - Asr shadow factor 1.00
  - The table prints Asr, Maghrib and Isha in 12-hour form ("03:13:00"); these were converted to 24-hour.
- Saved: tests/data/official/jordan.json (32 consecutive days, 2026-11-30 to 2026-12-31, Amman centre from OSM). Also observed: Dhuhr = solar transit + 0 to 1 min. Sunrise and Maghrib sit at about −2.1° solar altitude, roughly 5 min before and after geometric sunrise and sunset. This could be precaution or an elevation term: Amman is about 800–1000 m, and region 1 covers several governorates. **Limitation:** only the default listing window could be retrieved. The site's date-range search returns its "Error Page" for every date format tried (yyyy/MM/dd, dd/MM/yyyy, MM/dd/yyyy, dashes). So the data does not spread across a year.

## algeria — Ministry of Religious Affairs and Waqfs (Algeria)

- Authority: وزارة الشؤون الدينية والأوقاف, Algeria
- URLs tried:
  - https://marw.dz/مقالات-ودراسات/مواقيت-الصلاة. Search snippets say this is the official calendar page, with links for three reference cities: Algiers, Djelfa and Adrar. Other wilayas apply minute offsets from those cities.
  - https://marw.gov.dz/
  - https://marw.dz/وقت-أداء-صلاة-العصر
- Checked: 2026-12-01
- Basis: **not-found**. Every ministry host refused the connection or timed out from here (curl status 000; WebFetch "ECONNREFUSED 197.112.125.139:443"), so neither a statement nor a timetable could be read. The 18°/17°/Maliki figures circulating for Algeria come only from third-party sites and are not recorded here.
- Retry later: the reference-city calendars on marw.dz, or the ministry's official app «أذان الجزائر الرسمي» (com.issolah.marwalarm).

## tunisia — Ministry of Religious Affairs (Tunisia)

- Authority: وزارة الشؤون الدينية, Republic of Tunisia
- URLs:
  - Homepage widget «أوقات الصلاة» covering 42 cities: https://www.affaires-religieuses.tn/ar
  - Data endpoint: https://www.affaires-religieuses.tn/getData/<city>. City 1 is تونس.
- Checked: 2026-12-01
- Basis: **timetable-only**, but only one day can be retrieved.
  - The endpoint returns only today's row. The row is keyed by day and month with no year (`"date_priere":"30-NOVEMBRE"`, `created_at` 2020-10-13), which suggests a permanent day-of-year table.
  - Sample for Tunis, 30 Nov: Fajr 5:40, Dhuhr 12:15, Asr 14:45, Maghrib 17:06, Isha 18:35. No sunrise is given.
  - Dhuhr 12:15 against a solar transit of about 12:08 implies a Dhuhr offset of about +7 min. This is a single-day observation.
  - Other dates could not be requested: `getData/1/<date>` returns 404 and `?date=` is ignored.
  - No method statement was found on the site.
- Saved: none. Fewer than 12 days were available, and values must not be interpolated.

## oman — Ministry of Endowments and Religious Affairs (Oman)

- Authority: وزارة الأوقاف والشؤون الدينية, Sultanate of Oman
- URL: https://www.mara.gov.om/arabic/calendar_page2.asp. This is the «عرض أوقات الصلاة لشهر» form, which takes year, month and CityID (0 = مسقط, about 100 places). It is linked from https://www.mara.gov.om/arabic/calendar.html.
- Checked: 2026-12-01
- Basis: **timetable-only**. No angle statement was found on the ministry site.
- Observed (measured, not stated), Muscat 2026:
  - Fajr about 17.8–18.0° and Isha about 17.9–18.3°, which fits 18°/18°
  - Dhuhr = solar transit + about 5 min
  - Asr = Shafi Asr + about 5 min (the apparent shadow factor of 1.04–1.09 is only the +5 min shift)
  - Maghrib at about −1.8 to −2.0° solar altitude, about 4–5 min after sunset. This suggests a +5 min precaution on Dhuhr, Asr and Maghrib.
  - Sunrise matches the geometric sunrise (about −0.75°).
  - The table prints afternoon times in 12-hour form; these were converted.
- Saved: tests/data/official/oman.json (24 days, 1st and 15th of each month of 2026). Muscat centre 23.5880, 58.3829 is from OSM.

## qatar — Ministry of Awqaf (Qatar)

- Authority: Ministry of Endowments and Islamic Affairs (وزارة الأوقاف والشؤون الإسلامية), State of Qatar
- URLs:
  - Prayer widget on https://www.islam.gov.qa/
  - The widget's API: `https://meiaservicesext.islam.gov.qa/ServicesBrokerGatewayAPI/api/PrayerTimes?date=DD-MM-YYYY`. The base URL comes from https://www.islam.gov.qa/assets/appsettings.json, `ServiceGatewayBrokerAPIURL`.
- Checked: 2026-12-01
- Basis: **timetable-only**. No method statement was found on the ministry site.
- Observed (measured, not stated), national/Doha table, 2026:
  - Fajr about 18.1–18.2°, which fits 18°
  - Isha = Maghrib + 90 min on all sampled days, **including Ramadan days** (2026-03-01 and 2026-03-15, Hijri month 9, still 90 min). This differs from Umm al-Qura's 120 min in Ramadan.
  - Asr shadow factor 1.00
  - Dhuhr = transit (±0.5 min)
  - Maghrib at about −1.2° solar altitude (about 1–2 min after sunset)
  - On Fridays the API names the Dhuhr slot "Jummah".
- Saved: tests/data/official/qatar.json (24 days, 1st and 15th of each month of 2026, with `hijri_month`). Doha centre 25.2854, 51.5310 is from OSM.

## palestine — Ministry of Awqaf (Palestine)

- Authority: وزارة الأوقاف والشؤون الدينية. The site found is https://palwakf.ps/ar, the Gaza-based ministry (footer: «غزة الرمال الجنوبي»).
- Checked: 2026-12-01
- Basis: **not-found** for the method. Only a one-day footer widget is available, server-rendered with no API or date parameter. On 2026-11-30 it showed: الفجر 5:49, الظهر 12:31, العصر 3:20, المغرب 5:42, العشاء 7:02.
  - Dhuhr 12:31 is about one hour after Gaza's solar transit (about 11:31 at UTC+2), which suggests the widget's clock offset is stale. Not usable as a reference.
  - The Ramallah ministry (awqaf.ps / pal-wakf) returned only a 720-byte stub.
- Saved: none

## kuwait — Ministry of Awqaf (Kuwait)

- Authority: وزارة الأوقاف والشؤون الإسلامية, Kuwait. Site: https://www.awqaf.gov.kw/ar
- Checked: 2026-12-01
- Basis: **not-found**. The ministry homepage has no prayer-time table, API or method statement. The ministry posts daily times only as images on its X account (@Kwt_awqaf), which cannot be fetched without login. https://www.islam.gov.kw/ did not connect.
- Saved: none

## emirates — UAE General Authority of Islamic Affairs & Endowments (Awqaf)

- Authority: الهيئة العامة للشؤون الإسلامية والأوقاف (Awqaf UAE). Site: https://www.awqaf.gov.ae/prayer-times
- Checked: 2026-12-01
- Basis: **not-found**. The site is a single-page app. Its bundle (`/assets/index-DxVfYABM.js`) calls a "v3" prayerTime API with endpoints `prayerTimesBetween`, `emiratesAndCities` and `prayerTimeByDateAndCity`. The API host and paths are obfuscated with a string-table cipher, and no public method statement was found. Without an authority URL these could not be called. No angle statement was found.
- Saved: none

## dubai — IACAD Dubai

- Authority: Islamic Affairs and Charitable Activities Department, Dubai (دائرة الشؤون الإسلامية والعمل الخيري)
- URLs tried: https://www.iacad.gov.ae/ and https://www.iacad.gov.ae/ar/prayer-times, both HTTP 403 (bot block) from here
- Checked: 2026-12-01
- Basis: **not-found**
- Saved: none

## syria — Syria

- Authority: Ministry of Awqaf, Syria
- Checked: 2026-12-01
- Basis: **not-found**. https://www.awqaf.gov.sy/ did not connect (status 000). No other official Syrian timetable was located.
- Saved: none

## iraq — Iraq (Sunni Endowment)

- Authority: ديوان الوقف السني, Iraq
- Checked: 2026-12-01
- Basis: **not-found**. https://www.sunniaffairs.gov.iq/, https://sunni-waqf.gov.iq/ and https://www.sunniwaqf.iq/ did not connect (status 000).
- Saved: none

## sudan — Sudan

- Authority: Ministry of Religious Affairs and Endowments, Sudan
- Checked: 2026-12-01
- Basis: **not-found**. https://www.mra.gov.sd/, https://www.mora.gov.sd/ and https://www.irsa.gov.sd/ did not connect (status 000). No official timetable was located.
- Saved: none

## libya — Libya

- Authority: General Authority of Awqaf and Islamic Affairs, Libya
- Checked: 2026-12-01
- Basis: **not-found**. https://www.awqaf.gov.ly/ returned HTTP 403 (bot block).
- Saved: none

## tehran — Institute of Geophysics, University of Tehran

- Authority: Institute of Geophysics, University of Tehran (موسسه ژئوفیزیک دانشگاه تهران), which publishes the official Iranian calendar and oghat-e shar'i
- URLs tried: https://calendar.ut.ac.ir/Fa/, https://calendar.ut.ac.ir/Fa/Prayer and https://geophysics.ut.ac.ir/. All return only a roughly 6 KB JavaScript challenge page («در حال انتقال به سایت مورد نظر هستید...»), so no content is reachable without a real browser.
- Checked: 2026-12-01
- Basis: **not-found** (blocked by an anti-bot interstitial). Retry with a browser session (Playwright).
- Saved: none

## jafari — Shia Ithna-Ashari, Leva Institute (Qum)

- Authority: Leva Research Institute, Qum
- URLs tried: https://www.leva.ir/ and http://leva.ir/, which did not connect (status 000)
- Checked: 2026-12-01
- Basis: **not-found**. No statement of the angles or of the **midnight rule** could be read from the authority. Nothing is recorded from secondary sources.
- Saved: none
