# Group B — official method sources

Checked 2026-12-01. Aggregators, Wikipedia and other prayer-time libraries were not used as sources.

## malaysia

- Authority: Jabatan Kemajuan Islam Malaysia (JAKIM), e-Solat, Malaysia. Angle statement from the Selangor state mufti department (Jabatan Mufti Negeri Selangor), which is part of Malaysia's official falak administration.
- URLs:
  - Timetable (JAKIM e-Solat API, zone WLY01 Kuala Lumpur/Putrajaya, 2026): https://www.e-solat.gov.my/index.php?r=esolatApi/takwimsolat&period=year&zone=WLY01
  - Statement: https://www.muftiselangor.gov.my/2025/07/03/15-taudhih-al-falak-fajar-sadiq-dalam-menentukan-permulaan-waktu-solat-subuh/ (Taudhih Al-Falak #15, 2025-07-03)
- Date checked: 2026-12-01
- Basis: **stated** for Fajr. The Isha angle is only quoted historically. Other values come from the timetable only.
- Stated values:
  - Fajr 18° (since 2019; previously 20°, Kelantan 19°). Quotes: "Parameter altitud matahari pada 20° di bawah ufuk telah digunakan di Malaysia bagi menetapkan permulaan waktu solat Subuh sehingga pada tahun 2019, kemudian nilai ini berubah kepada 18°." and "Muzakarah Falak Peringkat Kebangsaan Tahun 2019 ... untuk mengubah altitud matahari di bawah ufuk bagi penentuan awal waktu solat Subuh di Malaysia sedia ada iaitu 20° (Kelantan 19°) kepada 18°."
  - Isha 18°. This appears only as the classical Malaysian reference (Syeikh Tahir Jalaluddin): "18 darjah bagi waktu Isyak dan 20 darjah bagi waktu fajar." It is not restated as current JAKIM policy on this page.
  - Asr: Shafi'i, inferred from the timetable and the national madhhab. No quote was found.
  - Ihtiyati (precaution) minutes: not stated in any official source found. Timetable times are given to the minute.
- Timetable: tests/data/official/malaysia.json, 24 days (the 1st and 15th of every month in 2026), Kuala Lumpur. Coordinates are Kuala Lumpur city centre (OSM, approximately 3.1478, 101.6953).

## malaysia2

- Authority: no official second Malaysian variant could be confirmed.
- Date checked: 2026-12-01
- Basis: **not-found**
- What was tried and found:
  - Mufti Selangor (same URL as for malaysia) says the pre-2019 values were "20° (Kelantan 19°)" for Fajr. Every state now uses 18°.
  - Kelantan (Mufti Kelantan / MAIK) moved its Fajr angle from 19° to 18° on 1 Ramadan 1441 (24 April 2020), so it also uses 18° now. The only source for this is a press report (Sinar Harian, https://www.sinarharian.com.my/article/79910/edisi/kelantan/waktu-solat-subuh-di-kelantan-ditambah-empat-minit), not the authority's own page.
  - An undated non-official document says Kelantan uses Isha 17°. No official current statement was found.
  - Searches for a JAKIM or Muzakarah Falak table of per-state angles found nothing.
- Conclusion: no state currently uses different angles according to an official source. The only official evidence of a variant is the historical "20° Fajr" (or "19°" for Kelantan) before 2019/2020. No timetable was saved.

## turkey

- Authority: T.C. Diyanet İşleri Başkanlığı (Presidency of Religious Affairs), Ankara, Türkiye
- URLs:
  - Temkin rules: https://vakithesaplama.diyanet.gov.tr/temkin.php
  - Angles: Diyanet press statement https://www.diyanet.gov.tr/tr-TR/Kurumsal/Detay/2921/basin-aciklamasi
  - Istanbul coordinates (41.012, 28.974), as given by Diyanet itself: https://vakithesaplama.diyanet.gov.tr/vakit_kiyaslamalari.php
  - Timetable (yearly table on the city page, 2026): https://namazvakitleri.diyanet.gov.tr/tr-TR/9541/istanbul-icin-namaz-vakti
- Date checked: 2026-12-01
- Basis: **stated**
- Stated values:
  - Fajr (imsak) 18°, Isha (yatsı) 17°. Quote: "Başkanlık takvimlerinde yatsı vakti için güneşin 17º ufkun altına inişinin, imsak vakti için ise güneşin ufka 18º yaklaşması ölçüsünün esas kabul edildiği ..." (press statement). Also: "Başkanlığımız 1982 yılında imsak vaktinden temkini kaldırdığı sırada ... 19º yerine bilimsel bir kriter olan 18º'yi benimsemiştir."
  - Temkin (minute offsets) are imsak 0, sunrise −7, dhuhr +5, asr +4, maghrib +7, isha 0. Quotes from temkin.php:
    - "güneş doğuş-batışta 7 dakika temkin uygulanmakta ve güneşin doğuşundan 7 dakika öncesi sabah namazının son vakti, güneşin batışından 7 dakika sonrası da akşam namazı vaktinin başlangıcı olarak belirlenmektedir."
    - "ikindi vaktinde 4 dakikalık bir temkin yeterli görülmekte, öğle vaktinde ise ... güneşin tam tepede olduğu vakitten 5 dakika geçtikten sonra öğle namazı vakti başlatılmaktadır."
    - "İmsak ve yatsı vakitlerinde ise herhangi bir temkin uygulaması yoktur."
    - The published "Güneş" column is therefore sunrise minus 7 minutes, not true sunrise.
  - Maghrib: sunset + 7 min (from the temkin rule above).
  - Asr: no explicit Diyanet quote was found. The timetable uses the first shadow (asr-ı evvel, i.e. Shafi'i-style shadow factor 1). This is inferred from the times: Istanbul on 01 Dec 2026 has Asr 15:22 and Maghrib 17:44.
  - High latitude: the 1/3-of-the-shar'i-night rule comes from the 2021 International Prayer Times Congress (Diyanet together with the European Council for Fatwa). It is only reported secondhand (TRT Haber https://www.trthaber.com/haber/guncel/uluslararasi-namaz-vakitleri-kongresi-sona-erdi-612071.html). No Diyanet primary text was found.
- Timetable: tests/data/official/turkey.json, 24 days (the 1st and 15th of every month in 2026), İstanbul. The columns map imsak→fajr and güneş→sunrise (sunrise includes the −7 min temkin).

## indonesia

- Authority: Kementerian Agama RI, Ditjen Bimas Islam (Ministry of Religious Affairs, Indonesia)
- URLs:
  - https://kemenag.go.id/nasional/kriteria-waktu-subuh-20-derajat-benar-secara-fikih-dan-sains-qq3pfh (Dec 2020, Dirjen Bimas Islam Kamaruddin Amin). Mirrored on the Kemenag regional site https://sulsel.kemenag.go.id/wilayah/kriteria-waktu-subuh-20-derajat-benar-secara-fikih-dan-sains-lyyl4
  - https://kemenag.go.id/video/pengukuran-fajar-di-timau-konfirmasikan-jadwal-salat-subuh-benar-nde (2022 confirmation of −20° at the Timau observatory)
  - Jurnal Bimas Islam (Kemenag journal): https://jurnalbimasislam.kemenag.go.id/jbi/article/download/166/114/519
  - Timetable tool: https://bimasislam.kemenag.go.id/jadwalshalat
- Date checked: 2026-12-01
- Basis: **stated**, but verified only through search-engine snippets. Every *.kemenag.go.id host refused the connection (ECONNREFUSED or timeout) from this network on 2026-12-01, so the full pages and the timetable could not be fetched.
- Stated values (taken from search snippets of the Kemenag pages above):
  - Fajr −20°. kemenag.go.id snippet: the Subuh criterion of "matahari -20 (minus dua puluh) derajat" is "benar secara fikih dan sains". The 2022 Timau measurement "konfirmasikan jadwal salat Subuh benar".
  - Isha −18° and syuruq −1°. Jurnal Bimas Islam snippet: "Isya = h = -18⁰, Subuh = h = -20⁰, Syuruq = -01⁰".
  - Ihtiyat (safety margin) +2 min on every prayer and −2 min on syuruq; Imsak = Subuh − 10 min. These widely cited Kemenag criteria were not confirmed from a reachable official page. Treat them as unverified.
  - Asr: Shafi'i. Not quoted from an official source.
- Timetable: none saved (the Bimas Islam site was unreachable). Count 0.
- TODO: re-fetch from a network that can reach kemenag.go.id.

## singapore

- Authority: Majlis Ugama Islam Singapura (MUIS), Singapore
- URLs:
  - Timetable 2026, a CSV dataset published by MUIS on data.gov.sg: https://data.gov.sg/datasets/d_d441e7242e78efc566024dd5b0d9829c/view (MuslimPrayerTimetable2026.csv, 365 rows; columns Subuh, Syuruk, Zohor, Asar, Maghrib, Isyak).
  - MUIS PDF timetables (2024–2027) are linked from https://www.muis.gov.sg/resources/islamic-calendar/
- Date checked: 2026-12-01
- Basis: **timetable-only**. Neither the MUIS pages nor the 2027 timetable PDF (fetched and searched) state the angles. The commonly cited values (20°/18°) come only from aggregators and libraries, so they are not recorded here.
- Asr: Shafi'i is assumed from the times (Asar ≈ 16:34 on 01 Jan). MUIS does not state it.
- Timetable: tests/data/official/singapore.json, 24 days (the 1st and 15th of every month in 2026). MUIS publishes one timetable for the whole island. Coordinates are the Singapore city centre (OSM, approximately 1.2897, 103.8501).

## maldives

- Authority: Ministry of Islamic Affairs (now Ministry of Islamic Affairs and Endowments), Malé, Maldives
- Date checked: 2026-12-01
- Basis: **not-found**
- What was tried and found:
  - https://islamicaffairs.gov.mv/, https://www.islamicaffairs.gov.mv/ and https://mira.gov.mv/ all returned HTTP 403 to both curl and WebFetch.
  - Web search found no official statement of angles. The ministry is known to publish fixed island-by-island tables (via the "namaadhu" app), but no copy hosted by the ministry was reachable.
  - https://namaadhuvaguthu.com/ is a third-party project ("A project by dash8x"). It is not official, so it was not used. The GitHub repackaging of the namaadhu_app data was not used either.
- Timetable: none saved. Count 0.

## kazakhstan

- Authority: Қазақстан мұсылмандары діни басқармасы (ҚМДБ, Spiritual Administration of Muslims of Kazakhstan), muftyat.kz, Astana
- URLs:
  - Statement: "ҚМДБ: НАМАЗ УАҚЫТТАРЫ ӨЗГЕРДІ" (2016-06-03, Shariah and Fatwa Department of ҚМДБ): https://www.muftyat.kz/kk/news/qmdb/2016-06-03/7309-kmdb-namaz-uakyttary-ozgerdi/
  - Official prayer-times page: https://www.muftyat.kz/ru/namaz_times/
  - JSON API used for the timetable: https://api.muftyat.kz/prayer-times/2026/51.133333/71.433333
- Date checked: 2026-12-01
- Basis: **stated**
- Stated values (2016 article):
  - Method basis: ҚМДБ adopted ISNA-style 15°/15°. Quote: "ҚМДБ-ның Шариғат және пәтуа бөлімі және В.Г.Фесенкова атындағы астрофизикалық институты жаңа намаз уақыттарын есептеуде Солтүстік Америкалық Ислам қауымдастығы (ISNA) 15°/15° ..." Above 48°N they also used Russian and Tatarstan practice for summer times.
  - Fajr 15°, capped by the rule "Егер күннің 15°-ғы орналасқан жерінен таң ату аралығындағы уақыт 1,5 сағаттан көп болса, онда таң намазының уақыты күн шығу уақытынан 2 сағат алдын кіреді." (If the 15° dawn is more than 1.5 h before sunrise, Fajr = sunrise − 2 h. The wording 1.5 h vs 2 h is as published.)
  - Isha 15°, capped by the rule "Егер күн дискінің көкжиекке батуы мен көкжиектен төмен 15°-қа орналасу уақыт аралығы 1,5 сағаттан артық болса құптан намазының уақыты күн батқаннан 1,5 сағат өткеннен кейін кірген болып есептеледі." (Isha is at most sunset + 1.5 h.)
  - Asr: Hanafi. Quote: "аср намазы Ханафи мәзһабы бойынша кез келген заттың көлеңкесінің ұзындығы екі есе болғанда кіреді."
  - Distance note: "әр 30 шақырымға алыстауынан 1 минут қосылады" (+1 minute per 30 km away from the computed point).
- Minute adjustments, found in the official page's own client script (method 'kmdb', https://www.muftyat.kz/ru/namaz_times/) and not in prose: for latitude < 48°, sunrise −3 and dhuhr/asr/maghrib +3 min; for latitude ≥ 48°, sunrise −5 and dhuhr/asr/maghrib +5 min. Fajr and isha get 0. The high-latitude setting is 'AngleBased'. In the API data for Astana, maghrib is sunset + 5 min (e.g. 2026-01-01: sunset 16:18, maghrib 16:23).
- Timetable: tests/data/official/kazakhstan.json, 24 days (the 1st and 15th of every month in 2026), Astana at the coordinates the muftyat page uses by default (51.133333, 71.433333). Timezone is UTC+5 nationwide.

## tajikistan

- Authority: Маркази исломии Ҷумҳурии Тоҷикистон / Шӯрои уламо (Islamic Centre of the Republic of Tajikistan), Dushanbe
- URLs: https://shuroiulamo.tj/tj/namaz (the monthly table is loaded by POST to https://shuroiulamo.tj/tj/namaz/ntime with fmonth=MM&fyear=YYYY)
- Date checked: 2026-12-01
- Basis: **timetable-only**. No statement of angles or rules was found on shuroiulamo.tj.
- Observations from the table (not stated by the authority):
  - Dhuhr (пешин) is a fixed 12:40 all year.
  - In every saved row, isha (хуфтан) = shom + 90 min. For example, 2026-01-01 has shom 17:22 and хуфтан 18:52.
  - The table gives the end of bomdod and a "makruh" window before shom, but no explicit sunrise.
  - Asr is probably Hanafi (Tajik practice). This was not checked against a statement.
- Timetable: tests/data/official/tajikistan.json, 24 days (the 1st and 15th of every month in 2026), Dushanbe. It contains fajr, asr, maghrib and isha (range starts). Dhuhr (fixed 12:40) and sunrise are omitted. Coordinates are Dushanbe centre (OSM, approximately 38.5598, 68.7870).

## moscow

- Authority: the timetable and method statement come from Духовное управление мусульман Московской области (DUMMO, Spiritual Administration of Muslims of Moscow Region), http://dummo.ru. The federal ДУМ РФ (dumrf.ru) was checked first: its /namaz/ page has no timetable or method text, and no ДУМ РФ statement of angles was found. Only aggregator sites attribute "ДУМ РФ 16°/15°" to it, and those were not used.
- URLs:
  - Method statement: "Расписание молитв на 2020 год для города Москвы", http://dummo.ru/files/praytime2020.pdf
  - Timetable: "Расписание молитв на 2025 год. Московский регион.", http://dummo.ru/files/praytime2025.pdf. A 2024 edition is also at praytime2024.pdf. praytime2026.pdf returns 404.
- Date checked: 2026-12-01
- Basis: **stated** in the DUMMO 2020 edition.
- Stated values (2020 PDF):
  - Location: "Нулевой километр, (координаты 55°45'20.83''С 37°37'03.48''В), на поверхности, высота над уровнем моря 151 м."
  - Asr: Shafi'i/standard. Quote: "Метод рассчета времени Аср: стандартный (тень предмета после зенита удлиняется на длину более, чем одна высота предмета)."
  - Fajr 16° and Isha 15°, with a summer rule. Quote: "Время начала намазов Фаджр и Иша соответствует положению 16° и 15° Солнца под горизонтом кроме летнего периода с 26.04.20 по 17.08.20. В летний период время начала намазов Фаджр и Иша привязаны к 2 часам до восхода Солнца и 2 часам после захода Солнца."
  - Suhoor note: "Сухур желательно прекращать за 20 мин до указанного времени Фаджр."
  - The 2025 table does not restate the method. In summer 2025 it does not exactly follow the 2-hour rule (for example, 2025-06-15 has fajr 01:48 and sunrise 03:39, a 1 h 51 min gap), so the 2025 summer rule may differ from 2020's.
- Timetable: tests/data/official/moscow.json, 24 days (the 1st and 15th of every month in **2025**). Coordinates are converted from the DUMMO-stated Zero Kilometre point.

## southkorea

- Authority: Korea Muslim Federation (한국이슬람교, KMF), Seoul Central Mosque, Seoul
- URLs:
  - Method notice (2014-07-21): https://www.koreaislam.org/%ec%98%88%eb%b0%b0%ec%8b%9c%ea%b0%84%ed%91%9c/?uid=31&mod=document
  - Board heading: https://www.koreaislam.org/%ec%98%88%eb%b0%b0%ec%8b%9c%ea%b0%84%ed%91%9c/ shows "예배시간표(세계무슬림연맹/위도37.6/경도127/예배방향 서북서285.8도)".
  - Timetable PDF (Feb 2026 – Jan 2027): http://www.koreaislam.org/kislam_home/wp-content/uploads/2026/01/2026%EB%85%84-2%EC%9B%94-2027%EB%85%84-1%EC%9B%94-%EC%98%88%EB%B0%B0%EC%8B%9C%EA%B0%84%ED%91%9C-Prayer-Times-for-2026-February-2027-January.pdf
- Date checked: 2026-12-01
- Basis: **stated**. KMF says it uses the Muslim World League method with no manual corrections, for Seoul at 37.6°N, 127°E. It does not list the angles itself.
  - Quote (notice): "본 홈페이지의 예배시간표는 세계무슬림연맹(Muslim World League ...)의 예배시간계측법(임의보정 없음)에 따라 위도37.6 경도127 에 해당하는 서울특별시를 기준으로 발표됩니다." (The timetable follows the MWL calculation method, with no arbitrary corrections, for Seoul at latitude 37.6, longitude 127.)
  - Quote (PDF p.2): "This prayer timetable is based on the method of the Muslim World League(MWL)." and "The present timetable is for Gyonggi-do Province which includes cities like Seoul, Inchon, Anyang, Uijoeungbu."
  - Asr: not stated. The times are consistent with the standard (Shafi'i) shadow rule (2026-02-01: Asr 15:35, Maghrib 17:56).
- Timetable: tests/data/official/southkorea.json, 24 days (the 1st and 15th of each month, Feb 2026 – Jan 2027). Coordinates are the KMF-stated 37.6, 127.0. Data defect: in the PDF's January 2027 fajr column, 27 Jan reads 6:19 between 6:10 and 6:09. This is likely a typo in the source. That day was not sampled.

## austria

- Authority: Islamische Glaubensgemeinschaft in Österreich (IGGÖ), Vienna
- URLs:
  - Method page ("Berechnungsmethode und theologische Grundlagen"): https://www.derislam.at/service/einheitliche-gebetszeiten/islamischer-kalender-gebetszeiten/
  - Unified-calendar announcement (13.12.2022, in force from 1 Jan 2023): https://www.derislam.at/aktuelles/iggoe-vereinheitlichung-der-gebetszeiten-schafft-erleichterung-der-religioesen-praxis/
  - Monthly tables: https://www.derislam.at/service/einheitliche-gebetszeiten/gebetszeiten/?location=wien&month=M. Cities offered: Bregenz, Eisenstadt, Graz, Innsbruck, Klagenfurt, Linz, Salzburg, St. Pölten, Wien.
- Date checked: 2026-12-01
- Basis: **stated**. The method follows the Istanbul 2021 International Congress on unified prayer times. It is essentially the same as Diyanet's, but with **Isha at 16°**.
- Stated values (method page):
  - Fajr 18°: "Astronomisch entspricht dies dem Zeitpunkt, zu dem die Sonne 18 Grad unterhalb des Horizonts steht."
  - Isha 16°: "Astronomisch entspricht dies dem Zeitpunkt, zu dem die Sonne 16 Grad unterhalb des Horizonts steht."
  - Dhuhr: "Die Gebetszeit wird fünf Minuten nach dem astronomischen Sonnenhöchststand angesetzt."
  - Asr: shadow factor 1. "wenn der Schatten eines aufrechten Gegenstandes, abzüglich des Schattens zur Mittagszeit, die Länge des Gegenstandes selbst erreicht hat."
  - Temkin table: Fajr/Imsak 0, Schuruq "+7 Minuten" (the morning prayer ends 7 min before astronomical sunrise, so the published sunrise is −7), Dhuhr +5, Asr +4, Maghrib +7 ("Gebet beginnt 7 Min. nach astronomischem Sonnenuntergang"), Isha 0.
  - Minimum day/night: "Unterschreitet die Tag- oder Nachtdauer fünf Stunden ... werden die Zeiten so angepasst, dass eine Mindestdauer von je fünf Stunden für Tag und Nacht gewährleistet ist."
  - High latitude (Takdīr, north of 44.5°): "Das geschätzte Nachtgebet (Isha) wird berechnet, indem ein Drittel der islamischen Nachtdauer zur Zeit des Abendgebetes (Maghrib) addiert wird - sofern der berechnete astronomische Isha-Zeitpunkt nach diesem Drittel läge."
    - Fajr: "von der Sonnenaufgangszeit eine berechnete Zeitspanne abgezogen wird. Diese ergibt sich aus dem Verhältnis des Nachtdrittels zur Gesamtnacht, ergänzt um einen Korrekturfaktor von zwei Graden."
    - Transition: "Die Schätzung für das Nachtgebet beginnt 20 Minuten vor dem errechneten Schätzzeitpunkt, die Schätzung für das Morgengrauen 20 Minuten nach dem errechneten Schätzzeitpunkt. An Orten, an denen das Morgengrauen das ganze Jahr über astronomisch erkennbar ist, dient der 21. Juni als Referenztag für diesen Übergang."
- Timetable: tests/data/official/austria.json, 24 days (the 1st and 15th of each month, May 2026 – Apr 2027, rolling 12 months), Wien. The year was derived from the printed weekdays. Coordinates are Vienna centre (OSM, approximately 48.2082, 16.3738). An official JSON endpoint also exists: https://www.derislam.at/api/prayer-times/at/?lat=..&lon=.. (today's times only).

## czech

- Authority: unified Czech prayer timetable published by Islámská nadace v Praze / v Brně on islamweb.cz. The method was agreed by Ústředí muslimských obcí v ČR and the local communities (Praha, Brno, Karlovy Vary, Hradec Králové, Teplice) and both Islamic foundations.
- URLs:
  - Method page ("Výpočet časů modliteb v České republice"): https://www.islamweb.cz/casy/metoda.html
  - Timetables (190 Czech and Slovak cities, years 2026–2027): https://www.islamweb.cz/casy/mesta.php. Praha: https://www.islamweb.cz/casy/casy.php?city=123&month=M&year=2026
  - Secondary copy of the same statement from a member community (Olomouc, Al-Firdaus): https://www.alfirdaus.cz/CZ/casymodliteb
- Date checked: 2026-12-01
- Basis: **stated**. Fajr and Isha use the UOIF 12° method all year. In force since 2015; earlier tables used 15°.
  - Quotes: "Metodika Unie islámských organizací ve Francii využívá úhel 12 pro výpočet časů ranní modlitby (Fadžr) a stejný úhel pro výpočet času noční modlitby (Iša) po celý rok." and "Tato metoda je odlišná od současné metody, která používá stupeň 15."
  - History: unified since 2005, by agreement in Prague in 2004. During 2013–2014 there were complaints about mixing ISNA with an Umm al-Qura Isha rule in summer, and 12° was then chosen.
  - Calculation: "Časy modliteb jsou vypočítané podle matematických rovnic od Dr. Monzura Ahmeda z Birminghamu ve Velké Británii."
  - Not stated: Asr school, Maghrib/Dhuhr minute offsets, high-latitude rule. The page also tells readers not to use fixed city-to-city offsets.
- Timetable: tests/data/official/czech.json, 24 days (the 1st and 15th of each month, 2026), Praha. Coordinates are as printed on the timetable page: 50.08, 14.42, 259 m. Asr is marked shafi (inferred, not stated).

## switzerland

- Authority: Föderation islamischer Dachorganisationen Schweiz (FIDS / FOIS), with its member umbrella bodies (DAIGS, IGB, SIG, TISS and most cantonal federations). Unified Swiss times, published on fids.ch and in the SwissMosque app (swissmosque.ch).
- URLs:
  - Method: "FAQ zu SwissMosque" (PDF, March 2024): https://fids.ch/wp-content/uploads/2024/03/FAQ-Swissmosque.pdf
  - Timetables: https://fids.ch/gebetszeiten/ (19 cities). Zürich: https://fids.ch/gebetszeiten/zuerich/
- Date checked: 2026-12-01
- Basis: **stated**. The method is the Istanbul International Prayer Times Congress (2021) method: Fajr 18°, Isha 16°, with the one-third-night high-latitude estimate. This is the same as austria.
  - Quotes (FAQ p.2): "The real fajr time is taken as the time when the Sun is 18 degrees below the horizon before sunrise." and "The real isha time is taken as the time when the sun is 16 degrees below the horizon after sunset."
  - High latitude: "When the real isha time is after one-third of the night, it is determined by adding one-third of the night to the maghrib time." and "The determined fajr time is taken as the time found by subtracting the sum of one-third of the night and two-sixteenths of the night from the sunrise time." There is a 20-minute gradual transition (reference day 21 June), and "the latitude limit where the determined times are beginning to be applied is 44.5 degrees."
  - Day/night: minimum 5 hours: "the sunrise and sunset times are estimated according to the principle that day or night times cannot be lesser than 5 hours."
  - Asr: shadow factor 1: "when the shadow of an object is as much as itself, excluding the shadow that occurs when the Sun is at its highest point".
  - Tamkin: "7 minutes for maghrib / 0 minutes for isha / 0 minutes for fajr / 7 minutes for sunrise / 5 minutes for dhuhr / 4 minutes for asr". As with austria, the published sunrise is 7 min earlier than astronomical sunrise.
  - Note: the Bosnian community page https://ibc-zh.ch/gebetszeiten/ repeats the FIDS unification but also cites a fatwa that sets Isha at "1 Stunde und 20 Minuten nach dem Maghrib-Gebet" above 45°N. This is a community note, not the FIDS method.
- Timetable: tests/data/official/switzerland.json, **32 consecutive days only** (2026-11-29 to 2026-12-30), Zürich. FIDS pages show only a rolling ~32-day window. swissmosque.ch is a Firebase app with no public yearly table, and Internet Archive captures add no other months. So the ≥12-days-across-the-year spread could not be met from the authority. Coordinates are Zürich centre (OSM, approximately 47.3769, 8.5417).

## fribourg

- Authority: Association des Musulmans de Fribourg (AMF), Route de Saint-Nicolas de Flüe 20, CH-1700 Fribourg
- URLs:
  - Download page: https://amfr.ch/telecharger-les-horaires-de-prieres/
  - Monthly PDFs, "HORAIRES DES PRIERES DE FRIBOURG – <MOIS>/2026", e.g. https://amfr.ch/wp-content/uploads/2026/01/01.2026.pdf (others under uploads/2026/01, 2026/02 for Feb–Mar, and 2026/07 for July)
- Date checked: 2026-12-01
- Basis: **timetable-only**. The PDFs and the site state no angles, Asr school or offsets. The Maghrib→Isha gap varies (84–92 min across the year), so it is not a fixed interval.
- Timetable: tests/data/official/fribourg.json, 24 days (the 1st and 15th of each month, 2026), Fribourg. Asr is marked shafi (inferred from times). Coordinates are Fribourg centre (OSM, approximately 46.8065, 7.1619).

## belgium

- Authority: Exécutif des Musulmans de Belgique (EMB) / Moslimexecutieve, Conseil des Théologiens (Raad der Theologen), Brussels
- URLs:
  - Latest yearly calendar found: "Horaire des prières pour Bruxelles et Charleroi – Année 2023" (NL cover: "Gebedstijden Antwerpen en omgeving"), https://www.embnet.be/sites/default/files/prieres/horaire_priere_emb_2023.pdf. Retrieved from the Internet Archive capture https://web.archive.org/web/20230130162442/https://www.embnet.be/sites/default/files/prieres/horaire_priere_emb_2023.pdf, because embnet.be now returns HTTP 403. The domain also hosts unrelated SEO content from 2024 on.
  - Older EMB yearly calendars exist in the archive for 2017 and 2019–2022 (e.g. …/prieres/calender_emb_2022.pdf, …/prieres/horaire_des_prieres_-_2021_fr.pdf). The old page https://www.embnet.be/fr/horaires-des-prieres (2019 capture) linked "calendrier_fr-nl_2019.pdf".
- Date checked: 2026-12-01
- Basis: **timetable-only**. No angles or Asr school are stated. The only method statement is about high-latitude Maghrib/Isha (NL remarks in the 2023 calendar): "De beslissing van de Raad der Theologen betreffende de gebeden van maghreb en ‘isjâ, gedurende de periode dat de gegevens van het vastleggen van deze tijden onduidelijk of zelfs afwezig zijn (vanaf 45 ste breedtegraad, en van begin mei tot eind juli), is gebaseerd op de dichtste benadering van deze tekens." The calendar also says that in this period combining the two prayers ("jam‘oe taqdîm") is permitted.
  - Observed in the table: Isha is held near-constant in summer (e.g. 23:33 from 1–12 Aug 2023) and Fajr is capped (03:24 on both 15 Jul and 1 Aug). The calendar prints city offsets in minutes (e.g. Gent −6, Liège +3/−2 …) relative to the base city. These are not used.
- Timetable: tests/data/official/belgium.json, 24 days (the 1st and 15th of each month, **2023**), Bruxelles. No 2024–2026 EMB calendar was found. Asr is marked shafi (inferred). Coordinates are Brussels centre (OSM, approximately 50.8467, 4.3525).

## luxembourg

- Authority: Assemblée de la Communauté Musulmane du Grand-Duché de Luxembourg (Shoura)
- URLs:
  - 2026 vaktija (Bosnian-language edition, 12 monthly pages headed "VAKTIJA <MONTH> 1447/2026 – ASSEMBLÉE DE LA COMMUNAUTÉ MUSULMANE DU GRAND-DUCHÉ DE LUXEMBOURG – WWW.SHOURA.LU"): https://shoura.lu/wp-content/uploads/2026/02/Vaktija-2026.-BA.pdf
  - Older editions: https://shoura.lu/wp-content/uploads/Vaktije/2024/VaktijaFRversion.pdf, https://shoura.lu/wp-content/uploads/2023/06/Vaktija-FR-version.pdf. The Shoura also uses the myShoura (Masjidbox) app.
- Date checked: 2026-12-01
- Basis: **timetable-only**. No angles, Asr school or offsets were found on shoura.lu (FAQ, downloads) or in the PDFs.
  - Observed: Fajr is about 84 min before sunrise and Isha about 85 min after Maghrib on 1 Jan. This is shorter than 18° and suggests a lower angle, but that is not stated.
- Timetable: tests/data/official/luxembourg.json, 24 days (the 1st and 15th of each month, 2026). The sheet names no city, so Luxembourg City is assumed (OSM, approximately 49.6116, 6.1319). Asr is marked shafi (inferred).
