# Hijri month decisions and official sources

Research snapshot, 4 December 2026. [Machine-readable directory](hijri-sources.csv) · [Dated month starts and original evidence](../data/hijri.tsv) · [Rust example](../examples/hijri.rs)

## Which date should an app show?

A religious authority normally establishes the **first daytime of a month**. Add local civil days from that point. Eid al-Fitr is 1 Shawwal. Eid al-Adha is 10 Dhu al-Hijjah, nine days after that authority's month start. Use the Saudi ruling for Hajj in Mecca. Keep the user's local Eid calendar separate.

| Evidence | User-facing label | Example |
|---|---|---|
| Final decision, including a named decision relayed by an official news service | Announced by the selected authority | [UAE](https://www.wam.ae/en/article/bz9l2ze-breaking-thursday-completes-ramadan-friday-marks) observed Eid al-Fitr on 20 March 2026. [Singapore](https://www.muis.gov.sg/resources/media-releases/announcement-by-mufti-for-the-month-of-syawal-1447h-2026-for-singapore/) observed it on 21 March. |
| Published institutional timetable | Published calendar | [Diyanet](https://vakithesaplama.diyanet.gov.tr/icerik.php?icerik=154) lists 9 March and 16 May for the two Eids in 2027. [MUIS](https://www.muis.gov.sg/resources/islamic-calendar/) lists 10 March and 17 May. |
| No applicable publication | Estimated, awaiting the authority | The civil algorithm supplies continuity. Never send a confirmed Eid notification from this result. |

For 1447 AH, [Saudi Arabia](https://spa.gov.sa/en/N2587986) established 18 May 2026 as 1 Dhu al-Hijjah. [Bangladesh](https://www.bssnews.net/news-flash/388240) announced Eid on 28 May, implying a local start on 19 May. Both rulings can be represented without a global offset.

## What was checked

The bundle has **160 month starts for 35 authority IDs**. There are 89 decisions and 71 calendar starts. Coverage varies by authority and month. No future sighting is assumed. The directory is broader than the data.

For the original 0.3.0 snapshot, the local HTTP check returned success for 70 of the 75 distinct evidence URLs. Three Bangladesh Sangbad Sangstha pages denied automated access and two Indonesian ministry pages could not be fetched locally. Their indexed official reports supplied the dates. Check those links manually before redistribution. HTTP success alone does not validate a ruling. The Oman announcements were checked against the ministry's Arabic statement images. Moroccan rows link to the public broadcaster's dated reports of ministry decisions because several ministry archive links no longer resolved.

### Arab League coverage

All 22 members have at least one record. Only AE and SA have all twelve starts for 1448 AH. Planning dates can change. Use explicit authority IDs for Iraq (`IQ-SUNNI`), Lebanon (`LB-DAR`), Libya (`LY-COUNCIL`) and Yemen (`YE-ADEN`). The remaining 18 have a two-letter entry. A record for one month gives no assurance about another.

- Saudi Arabia retains the court decision for Muharram. Months 2–12 use the King Fahd Complex's Makkah edition of the Umm al-Qura timetable, with page links in each record.
- Djibouti has only a civil calendar record. La Nation identifies 1 Muharram as the Tuesday preceding its Thursday 18 June report. This does not establish a religious sighting.
- The Sudanese ruling explicitly makes 19 March 2026 day 30 of Ramadan, which puts day one on 18 February. Comoros follows its own Dar al-Ifta announcement relayed by Kuwait Government Online.
- Some publishers limit automated access. Indexed official reports supplied the Lebanese and Comorian wording. Verify originals and later corrections before relying on an announcement.

Month numbers run from 1 (Muharram) to 12 (Dhu al-Hijjah). **(C)** marks calendar evidence. Other entries are decisions. A dash means there are no records for that year.

| Country | Authority ID | 1447 recorded months | 1448 recorded months |
|---|---|---|---|
| Algeria | `DZ` | 9, 10, 12 | 1 |
| Bahrain | `BH` | 9, 10 | — |
| Comoros | `KM` | 9 | — |
| Djibouti | `DJ` | — | 1 (C) |
| Egypt | `EG` | 9, 10, 11, 12 | 1, 2, 3, 4, 5, 6 |
| Iraq | `IQ-SUNNI` | — | 1 |
| Jordan | `JO` | 9, 10 | — |
| Kuwait | `KW` | 9 | — |
| Lebanon | `LB-DAR` | 9, 10 | — |
| Libya | `LY-COUNCIL` | 10 | — |
| Mauritania | `MR` | 9, 10, 12 | 1, 2, 3, 4, 5, 6 |
| Morocco | `MA` | 9, 10, 11, 12 | 1, 2, 3, 4, 5, 6 |
| Oman | `OM` | 10, 11, 12 | — |
| Palestine | `PS` | 10 | — |
| Qatar | `QA` | 9, 10 | — |
| Saudi Arabia | `SA` | 9, 10, 12 | 1, 2 (C), 3 (C), 4 (C), 5 (C), 6 (C), 7 (C), 8 (C), 9 (C), 10 (C), 11 (C), 12 (C) |
| Somalia | `SO` | 9 | — |
| Sudan | `SD` | 9, 10 | — |
| Syria | `SY` | 10 | — |
| Tunisia | `TN` | 9, 10, 12 | 1 |
| United Arab Emirates | `AE` | 9, 10, 12 | 1 (C), 2 (C), 3 (C), 4 (C), 5 (C), 6 (C), 7 (C), 8 (C), 9 (C), 10 (C), 11 (C), 12 (C) |
| Yemen | `YE-ADEN` | 10 | — |

### UAE calendar for 1448 AH

The [Sheikh Zayed Grand Mosque Centre calendar](https://hijri.szgmc.gov.ae/en/knowledge-products/download/51) gives all twelve month starts. Its annual occasions on page 4 and the individual day pages give 8 February 2027 for the first fasting day, 10 March for Eid al-Fitr and 16 May for Eid al-Adha. These rows use `calendar`. Replace the relevant row with a dated `decision` when the authority rules. The [UAE government announcement](https://www.wam.ae/en/article/c0qknfa-sheikh-zayed-grand-mosque-centre-launches-uae) identifies the publisher. The reviewed PDF has SHA-256 `dfc1992cd7e705d8f24db637cffd2f103119b42806ad682678f4bccbe293d9c2`. The PDF itself is not bundled.

## Calculation and limits

- `on(date)` labels the Gregorian daytime. `at(instant, coordinates, zone)` uses rs-salah's solar calculation, including elevation and nearest-second sunset. It ignores displayed Maghrib offsets and polar substitutions. When sunset is unavailable, ask which local convention to follow. Use the daytime API for an authority-issued civil timetable.
- Dates without recorded starts use the [tabular Islamic civil calendar](https://aa.usno.navy.mil/faq/islamic), with Friday epoch 16 July 622 Julian, equivalent to 19 July 622 proleptic Gregorian. The 30-year cycle has 11 leap days. The projection fits missing starts between known boundaries in steps of 29 or 30 days. These are estimates. The existing Moonsighting Committee prayer method concerns twilight. Neither that method nor the tabular projection predicts [crescent visibility](https://aa.usno.navy.mil/faq/crescent).
- A recorded month start establishes days 1 through 29. Day 30 needs the next recorded start too. The weaker of the two sources determines its status. An estimated day one can still be the prior month's day 30 pending a ruling. `announced_eid` returns no date in the absence of a final decision.
- An ISO country code from rs-geoip can suggest an authority. Keep the selection editable, especially near borders, during travel and where communities differ. Never infer Saudi rulings from a missing country. Use separate identifiers for distinct authorities.
- Treat declarations as trusted inputs. The parser checks format, dates, duplicates and possible month lengths. It cannot verify the publisher, the accuracy of a transcription or the authenticity of downloaded data. A decision can be corrected later.

## Maintaining accuracy

The crate reads local data. Applications can load a replacement TSV after verifying the issuing authority and dates. The [visibility models](crescent.md) fill gaps when the caller supplies an observing site and policy. The directory includes HTML pages, PDFs, image announcements and official news reports. Links are research references and can change.

1. For manual verification, check for corrections when the authority issues a notice. Around day 29, check again after local sunset and after the authority meets. A once-daily morning poll can miss the first evening of Ramadan or Eid. If there is no ruling, keep the estimate visible as pending.
2. Prefer a dated ruling by the authority. A state news agency is useful when it explicitly relays that ruling. Distinguish invitations to observe, astronomy forecasts, greetings, public leave and final decisions. Some authorities determine dates by calculation. A final declaration qualifies regardless of the method used.
3. Record the first **Gregorian daytime** in the authority's jurisdiction. Resolve relative wording against the local publication date. A confirmed Eid al-Adha date implies day one nine civil days earlier. Read scanned bulletins directly. Keep a dated copy or content hash and review history upstream.
4. Add a tab-separated row with authority ID, AH year, month, first Gregorian daytime, kind (`calendar` or `decision`) and HTTPS evidence URL. Replace a superseded row for the same key. If authorities disagree, keep separate IDs. Never average them. Recheck adjacent planned months if a correction makes an interval impossible.
5. Validate a complete candidate using `HijriCalendar::from_tsv` before replacing the last known good snapshot. Verify its origin separately, for example with a signed manifest. Publish a changed snapshot atomically, retain the previous one on failure, and reload it in the app. The library does no I/O during lookups. The caller controls freshness and notifications.
6. Refresh the displayed Hijri day at local sunset and when a corrected decision arrives. Recalculate Ramadan-sensitive Isha intervals according to local policy. For an evening-based rule use `evening(date)`. A daytime fasting flag can differ on the first and last nights.

## Directory scope

The inventory covers [all 57 OIC members](https://www.mfa.gov.tr/OIC.en.mfa) and 19 additional jurisdictions or communities. It is a research inventory, with gaps. It cannot guarantee every government channel, every local school or an announcement for every month. Some links are older examples showing where to look.

- **Decision** means the bundle includes at least one decision attributed to this authority. A state broadcaster reporting a religious council does not make the council a government body.
- **Calendar** means the bundle includes a published schedule only. The UAE, Saudi Arabia and Singapore have both kinds.
- **Monitor** identifies a reporting or institutional lead. Check the actual declaration before importing.
- **Community** identifies a religious body with limited scope. There is no presumption of a government mandate.
- **Forecast** is astronomical guidance. **Gap** means no reliable decision channel was verified here. A contextual link alone cannot close a gap.

The dataset column counts recorded month starts, including future timetable entries. Blank coverage means no bundled dates. The [TSV](../data/hijri.tsv) holds the source URL for every row. Dates in that file are snapshots. In particular, a UAE planning calendar does not establish future UAE Eid declarations.

## OIC members

| Country or area | Status | Authority or channel and evidence | Dataset ID (decisions / calendar) | Scope |
|---|---|---|---|---|
| United Arab Emirates (AE) | Decision | UAE Council for Fatwa and Presidential Court via WAM · [www.wam.ae](https://www.wam.ae/en/article/bz9l2ze-breaking-thursday-completes-ramadan-friday-marks) · [fatwauae.gov.ae](https://fatwauae.gov.ae/) · [hijri.szgmc.gov.ae](https://hijri.szgmc.gov.ae/en/knowledge-products/download/51) | `AE` (3 / 12) | Use WAM final declarations. The Sheikh Zayed Grand Mosque Centre also issues a planning calendar. |
| Afghanistan (AF) | Monitor | Central crescent committee via Bakhtar · [bakhtarnews.af](https://bakhtarnews.af/dr/%D8%A7%D8%B7%D9%84%D8%A7%D8%B9%DB%8C%D9%87-%D9%87%DB%8C%D8%A6%D8%AA-%D9%85%D8%B1%DA%A9%D8%B2%DB%8C-%D8%B1%D8%A4%DB%8C%D8%AA-%D9%87%D9%84%D8%A7%D9%84) | — | The linked call solicits reports. Wait for the final ruling. |
| Albania (AL) | Community | Muslim Community of Albania · [www.kmsh.al](https://www.kmsh.al/wp-content/uploads/2026/01/Kalendari-KMSH-2026.pdf#page=11) | — | Institutional annual calendar. |
| Azerbaijan (AZ) | Monitor | Caucasus Muslims Office and State Committee for Religious Associations · [www.scara.gov.az](https://www.scara.gov.az/az/xeber/media/aciqlama/qmi-nin-resmi-teqviminden-basqa-muxtelif-dini-teqvimler-cap-ederek-yayanlar-qanunla-mesuliyyete-celb-oluna-bilerler) | — | Government reference to the religious calendar publisher. |
| Bangladesh (BD) | Decision | National Moon Sighting Committee via Bangladesh Sangbad Sangstha · [www.bssnews.net](https://www.bssnews.net/news-flash/370215) · [www.bssnews.net](https://www.bssnews.net/news-flash/388240) | `BD` (3 / 0) | The Islamic Foundation hosts committee meetings. |
| Burkina Faso (BF) | Monitor | Federation of Islamic Associations via AIB · [www.aib.media](https://www.aib.media/?p=142504) | — | Confirm the federation statement for the month. |
| Bahrain (BH) | Decision | Sharia sighting panel via Supreme Council for Islamic Affairs · [www.kuna.net.kw](https://www.kuna.net.kw/ar/News?newsId=3276365) · [www.scia.gov.bh](https://www.scia.gov.bh/MediaCenter/pressRelease/18032026.aspx) | `BH` (2 / 0) | Keep distinct community rulings separate. |
| Benin (BJ) | Monitor | La Nation · [lanation.bj](https://lanation.bj/actualites/tabaski-2025-les-musulmans-en-fete-le-6-juin) | — | Locate the original declaration. |
| Brunei (BN) | Decision | Ministry of Religious Affairs · [www.mora.gov.bn](https://www.mora.gov.bn/SitePages/Pengumuman.aspx?itemid=4649) · [www.mora.gov.bn](https://www.mora.gov.bn/Muat%20Turun%20Library/JPI/Kalendar/KALENDAR%20JPI%202026.pdf#page=1) | `BN` (1 / 0) | Prefer the approved proclamation over the annual taqwim. |
| Cote d'Ivoire (CI) | Decision | COSIM and CODISS via AIP · [www.aip.ci](https://www.aip.ci/cote-divoire-aip-la-fin-du-ramadan-celebree-vendredi-cosim-codiss/?amp=1) · [www.aip.ci](https://www.aip.ci/le-ramadan-1447-h-debute-le-mercredi-18-fevrier-2026-le-croissant-lunaire-a-ete-observe-a-korhogo-et-a-bondoukou-cosim-et-codiss/) | `CI-COSIM` (2 / 0) | Use CI-COSIM for the joint decision. |
| Cameroon (CM) | Monitor | Cameroon Tribune · [www.cameroon-tribune.cm](https://www.cameroon-tribune.cm/article.html/9571/fr.html/-cheikh-hamadou-banoufe-le-ramadan-sera-celebre-dimanche-lundi) | — | Find the final national commission decision. |
| Djibouti (DJ) | Calendar | Civil observance via La Nation · [www.lanation.dj](https://www.lanation.dj/nouvel-an-de-lhegire-les-djiboutiens-ont-celebre-le-1er-muharram-dans-le-recueillement/) | `DJ` (0 / 1) | The 18 June report identifies the preceding Tuesday as 1 Muharram. Civil calendar evidence only. |
| Algeria (DZ) | Decision | National crescent and religious times committee via APS · [www.aps.dz](https://www.aps.dz/algerie/actualite-nationale/mlqyvt6g-%D8%A7%D9%84%D8%AE%D9%85%D9%8A%D8%B3-%D8%A7%D9%94%D9%88%D9%84-%D8%A7%D9%94%D9%8A%D8%A7%D9%85-%D8%B4%D9%87%D8%B1-%D8%B1%D9%85%D8%B6%D8%A7%D9%86-%D8%A7%D9%84%D9%85%D8%A8%D8%A7%D8%B1%D9%83-%D8%A8%D8%A7%D9%84%D8%AC%D8%B2%D8%A7%D9%8A%D9%94%D8%B1) · [www.aps.dz](https://www.aps.dz/algerie/societe/mmxuv2vs-%D8%A7%D9%84%D8%AC%D9%85%D8%B9%D8%A9-%D8%A7%D9%94%D9%88%D9%84-%D8%A7%D9%94%D9%8A%D8%A7%D9%85-%D8%B9%D9%8A%D8%AF-%D8%A7%D9%84%D9%81%D8%B7%D8%B1-%D8%A7%D9%84%D9%85%D8%A8%D8%A7%D8%B1%D9%83-%D9%81%D9%8A-%D8%A7%D9%84%D8%AC%D8%B2%D8%A7%D9%8A%D9%94%D8%B1) · [www.aps.dz](https://www.aps.dz/algerie/societe/mpa81bg2-%D8%B9%D9%8A%D8%AF-%D8%A7%D9%84%D8%A7%D9%94%D8%B6%D8%AD%D9%89-%D8%B3%D9%8A%D9%83%D9%88%D9%86-%D9%8A%D9%88%D9%85-%D8%A7%D9%84%D8%A7%D9%94%D8%B1%D8%A8%D8%B9%D8%A7%D8%A1-27-%D9%85%D8%A7%D9%8A%D9%88-2026) · [www.aps.dz](https://www.aps.dz/algerie/societe/mqforx84-%D8%BA%D8%B1%D8%A9-%D8%B4%D9%87%D8%B1-%D9%85%D8%AD%D8%B1%D9%85-1448%D9%87%D8%AC%D8%B1%D9%8A-%D8%B3%D8%AA%D9%83%D9%88%D9%86-%D9%8A%D9%88%D9%85-%D8%A7%D9%84%D8%AB%D9%84%D8%A7%D8%AB%D8%A7%D8%A1-16-%D8%AC%D9%88%D8%A7%D9%86-2026) · [marw.gov.dz](https://marw.gov.dz/%D9%87%D9%84%D8%A7%D9%84-%D8%B1%D9%85%D8%B6%D8%A7%D9%86-0) | `DZ` (4 / 0) | Check the Ministry of Religious Affairs and Endowments. |
| Egypt (EG) | Decision | Dar al-Ifta · [www.dar-alifta.org](https://www.dar-alifta.org/ar/articles/details/11079/%D8%A8%D9%8A%D8%A7%D9%86-%D8%AF%D8%A7%D8%B1-%D8%A7%D9%84%D8%A7%D9%81%D8%AA%D8%A7%D8%A1-%D8%A7%D9%84%D9%85%D8%B5%D8%B1%D9%8A%D8%A9-%D8%AD%D9%88%D9%84-%D8%B1%D9%88%D9%8A%D8%A9-%D9%87%D9%84%D8%A7%D9%84-%D8%B4%D9%87%D8%B1-%D8%B4%D9%88%D8%A7%D9%84-%D9%84%D8%B9%D8%A7%D9%85-1447%D9%87%D9%80) · [dar-alifta.org](https://dar-alifta.org/ar/articles/details/12529/%D8%A8%D9%8A%D8%A7%D9%86-%D8%AF%D8%A7%D8%B1-%D8%A7%D9%84%D8%A7%D9%81%D8%AA%D8%A7%D8%A1-%D8%A7%D9%84%D9%85%D8%B5%D8%B1%D9%8A%D8%A9-%D8%AD%D9%88%D9%84-%D8%B1%D9%88%D9%8A%D8%A9-%D9%87%D9%84%D8%A7%D9%84-%D8%B4%D9%87%D8%B1-%D8%AC%D9%85%D8%A7%D8%AF%D9%89-%D8%A7%D9%84%D8%A7%D8%AE%D8%B1%D8%A9-%D9%84%D8%B9%D8%A7%D9%85-1448%D9%87%D9%80) | `EG` (10 / 0) | Monthly statements include years and the first Gregorian daytime. |
| Gabon (GA) | Monitor | Islamic Affairs Council via AGP · [agpgabon.ga](https://agpgabon.ga/fin-du-ramadan-celebration-de-laid-el-fitr-ce-vendredi/) | — | Earlier ruling example. |
| Gambia (GM) | Community | Supreme Islamic Council · [gsic.gm](https://gsic.gm/info-portal/moon-sighting/) | — | Check the council decision. |
| Guinea (GN) | Decision | Religious affairs ministry via AGP · [agpguinee.com](https://agpguinee.com/guinee-religion-musulmans-et-chretiens-entameront-respectivement-le-ramadan-et-le-careme/) | `GN` (1 / 0) | Only the evidenced month is included. |
| Guinea-Bissau (GW) | Monitor | National news agency ANG · [ang.gw](https://ang.gw/religiao-fieis-muculmanos-iniciam-hoje-jejum-do-ano-1445-de-ifiginal/) | — | Verify the local religious decision. |
| Guyana (GY) | Monitor | Central Islamic Organization of Guyana via Department of Public Information · [dpi.gov.gy](https://dpi.gov.gy/tag/central-islamic-organization-of-guyana-ciog/) | — | Confirm the chosen community and first day. |
| Indonesia (ID) | Decision | Ministry of Religious Affairs · [kemenag.go.id](https://kemenag.go.id/foto/pemerintah-tetapkan-1-syawal-1447-h-bertepatan-21-maret-2026) · [pta.kemenag.go.id](https://pta.kemenag.go.id/index.php/article/read/1-zulhijjah-1447-h-jatuh-pada-18-mei-2026-iduladha-27-mei-fwWS5) | `ID` (3 / 0) | Use the completed sidang isbat ruling. |
| Iraq (IQ) | Decision | Sunni Endowment via Iraqi News Agency · [ina.iq](https://ina.iq/ar/local/265937-.html) | `IQ-SUNNI` (1 / 0) | Use IQ-SUNNI only for this authority. Other authorities can differ. |
| Iran (IR) | Gap | National sighting bulletin unverified | — | Distinguish the official calendar from an actual crescent ruling. |
| Jordan (JO) | Decision | General Iftaa Department and Grand Mufti via Petra · [www.aliftaa.jo](https://www.aliftaa.jo/decision/1742/) · [petra.gov.jo](https://petra.gov.jo/grades/index.php/ar/news/%D9%85%D9%81%D8%AA%D9%8A-%D8%A7%D9%84%D9%85%D9%85%D9%84%D9%83%D8%A9-%D8%A7%D9%84%D8%AC%D9%85%D8%B9%D8%A9-%D8%A3%D9%88%D9%84-%D8%A3%D9%8A%D8%A7%D9%85-%D8%B9%D9%8A%D8%AF-%D8%A7%D9%84%D9%81%D8%B7%D8%B1-%D8%A7%D9%84%D9%85%D8%A8%D8%A7%D8%B1%D9%83-1) | `JO` (2 / 0) | Check the formal decision and Jordanian date. |
| Kyrgyzstan (KG) | Community | Muslim Spiritual Administration · [muftiyat.kg](https://muftiyat.kg/ru/news/koom/orozo-ait-namazynyn-programmasy/) | — | Confirm the declared date with the muftiate. |
| Comoros (KM) | Decision | Comoros Dar al-Ifta via Kuwait Government Online · [e.gov.kw](https://e.gov.kw/sites/kgoarabic/Pages/ApplicationPages/NewsDetail.aspx?nid=64408975) | `KM` (1 / 0) | The government report quotes the Comorian ruling. Keep this local date distinct from Kuwait. |
| Kuwait (KW) | Decision | Kuwait Sharia sighting committee via KUNA · [www.kuna.net.kw](https://www.kuna.net.kw/ar/News?newsId=3276352) | `KW` (1 / 0) | Verify the committee ruling for each month. |
| Kazakhstan (KZ) | Community | Spiritual Administration of Muslims of Kazakhstan · [www.muftyat.kz](https://www.muftyat.kz/kk/news/qmdb/2026-02-20/47786-ramazan-ajyinyi-kestes-2026/) | — | Religious calendar. Verify revisions. |
| Lebanon (LB) | Decision | Lebanese Dar al-Fatwa · [www.darelfatwa.gov.lb](https://www.darelfatwa.gov.lb/%D8%A8%D9%8A%D8%A7%D9%86-%D8%B5%D8%A7%D8%AF%D8%B1-%D8%B9%D9%86-%D9%85%D9%81%D8%AA%D9%8A-%D8%A7%D9%84%D8%AC%D9%85%D9%87%D9%88%D8%B1%D9%8A%D8%A9-%D8%A7%D9%84%D9%84%D8%A8%D9%86%D8%A7%D9%86%D9%8A%D8%A9-7/) · [www.darelfatwa.gov.lb](https://www.darelfatwa.gov.lb/%D8%A8%D9%8A%D8%A7%D9%86-%D8%B5%D8%A7%D8%AF%D8%B1-%D8%B9%D9%86-%D8%AF%D8%A7%D8%B1-%D8%A7%D9%84%D9%81%D8%AA%D9%88%D9%89-%D8%A8%D8%AA%D8%AD%D8%AF%D9%8A%D8%AF-%D9%8A%D9%88%D9%85-%D8%B9%D9%8A%D8%AF-%D8%A7/) | `LB-DAR` (2 / 0) | LB-DAR covers this authority only. Other councils can differ. |
| Libya (LY) | Decision | Dar al-Ifta research council via LANA · [lana.gov.ly](https://lana.gov.ly/post.php?id=353006&lang=ar) | `LY-COUNCIL` (1 / 0) | Use LY-COUNCIL for the Tripoli statement. |
| Morocco (MA) | Decision | Ministry of Habous and Islamic Affairs via SNRT · [snrtnews.com](https://snrtnews.com/ar/article/aid-al-fitr-celebre-vendredi-au-maroc-148469) · [snrtnews.com](https://snrtnews.com/ar/article/162081) | `MA` (10 / 0) | The public broadcaster reproduces the monthly ministry decisions. |
| Mali (ML) | Monitor | National moon observation commission via AMAP · [amap.ml](https://amap.ml/2021/04/13/mali-debut-du-ramadan-ce-mardi-13-avril-communique/) | — | Earlier government news example. |
| Mauritania (MR) | Decision | National crescent observation commission via AMI · [ami.mr](https://ami.mr/fr/archives/289830) · [ami.mr](https://ami.mr/fr/archives/291592) · [ami.mr](https://ami.mr/fr/archives/295406) · [ami.mr](https://ami.mr/fr/archives/296967) · [ami.mr](https://ami.mr/fr/archives/299051) · [ami.mr](https://ami.mr/fr/archives/300929) · [ami.mr](https://ami.mr/fr/archives/302148) · [ami.mr](https://ami.mr/fr/archives/304119) · [ami.mr](https://ami.mr/fr/archives/306047) | `MR` (9 / 0) | French and Arabic bulletins. |
| Maldives (MV) | Monitor | Ministry of Islamic Affairs via Public Service Media · [psmnews.mv](https://psmnews.mv/en/135827) | — | Find the dated ministry decision. |
| Malaysia (MY) | Decision | Keeper of the Rulers' Seal via RTM · [berita.rtm.gov.my](https://berita.rtm.gov.my/nasional/senarai-berita-nasional/senarai-artikel/umat-islam-di-malaysia-sambut-aidilfitri-pada-sabtu-21-mac/) · [berita.rtm.gov.my](https://berita.rtm.gov.my/nasional/senarai-berita-nasional/senarai-artikel/umat-islam-di-malaysia-mula-berpuasa-pada-khamis/) | `MY` (2 / 0) | Use the royal proclamation. |
| Mozambique (MZ) | Gap | National month decision channel unverified · [www.rm.co.mz](https://www.rm.co.mz/niassa-conselho-islamico-enaltece-a-promocao-da-paz-para-os-mocambicanos/) | — | Check the relevant local Islamic council. |
| Niger (NE) | Monitor | Islamic Council via ANP · [anp.ne](https://anp.ne/aid-el-fitr-2026-le-premier-ministre-salue-la-resilience-et-la-determination-du-peuple-a-construire-un-niger-nouveau/) | — | Seek an explicit first-day date. |
| Nigeria (NG) | Decision | Sultan of Sokoto and National Moon Sighting Advisory Committee via Voice of Nigeria · [von.gov.ng](https://von.gov.ng/sultan-declares-friday-20-march-as-eid-al-fitr/) | `NG` (1 / 0) | Use the declaration attributed to the Sultan. |
| Oman (OM) | Decision | Ministry of Endowments and Religious Affairs · [www.mara.gov.om](https://www.mara.gov.om/arabic/Newsdetails.aspx?NID=4723) · [www.mara.gov.om](https://www.mara.gov.om/arabic/Newsdetails.aspx?NID=5815) | `OM` (3 / 0) | The statement may be an image. Verify the signed date. |
| Pakistan (PK) | Decision | Central Ruet-e-Hilal Committee via religious affairs ministry and Radio Pakistan · [mora.gov.pk](https://mora.gov.pk/Detail/ZTNhOGU5YjEtZTBmMy00OWQ2LWJlNmMtNWUxNzBkNGJmY2Nl) · [www.radio.gov.pk](https://www.radio.gov.pk/19-03-2026/shawwal-moon-not-sighted-eid-ul-fitr-on-saturday) · [radio.gov.pk](https://radio.gov.pk/17-05-2026/moon-sighted-eid-ul-adha-to-be-celebrated-on-27-may) | `PK` (5 / 0) | Keep provincial alternatives separate. |
| Palestine (PS) | Decision | Grand Mufti via WAFA · [www.wafa.ps](https://www.wafa.ps/news/2026/3/18/%D8%A7%D9%84%D9%85%D9%81%D8%AA%D9%8A-%D8%BA%D8%AF%D8%A7-%D8%A7%D9%84%D9%85%D8%AA%D9%85%D9%85-%D9%84%D8%B4%D9%87%D8%B1-%D8%B1%D9%85%D8%B6%D8%A7%D9%86-%D9%88%D8%A7%D9%84%D8%AC%D9%85%D8%B9%D8%A9-%D8%A3%D9%88%D9%84-%D8%A3%D9%8A%D8%A7%D9%85-%D8%B9%D9%8A%D8%AF-%D8%A7%D9%84%D9%81%D8%B7%D8%B1-144006) | `PS` (1 / 0) | Use the local ruling. |
| Qatar (QA) | Decision | Ministry of Endowments crescent committee via QNA · [qna.org.qa](https://qna.org.qa/en/news/news-details?date=18%2F03%2F2026&id=crescent-moon-sighting-committee-eid-al-fitr-starts-on-friday) · [qna.org.qa](https://qna.org.qa/en/news/news-details?date=17%2F02%2F2026&id=qatar-announces-start-of-ramadan-on-wednesday) | `QA` (2 / 0) | Calendar House predictions alone are insufficient. |
| Saudi Arabia (SA) | Decision | Supreme Court via Saudi Press Agency · [spa.gov.sa](https://spa.gov.sa/fr/N2516831) · [spa.gov.sa](https://spa.gov.sa/fr/N2541066) · [spa.gov.sa](https://spa.gov.sa/en/N2587986) · [spa.gov.sa](https://spa.gov.sa/N2613175) · [qurancomplex.gov.sa](https://qurancomplex.gov.sa/files/prayer-calendar-1448-makkah.pdf) · [www.ummulqura.org.sa](https://www.ummulqura.org.sa/en) | `SA` (4 / 11) | Use the court for pilgrimage dates. Umm al-Qura is a planning reference. |
| Sudan (SD) | Decision | Islamic Fiqh Academy via Radio Sudan · [sudanradio.net](https://sudanradio.net/?p=66130) | `SD` (2 / 0) | The ruling identifies 19 March as day 30 of Ramadan and 20 March as 1 Shawwal. |
| Sierra Leone (SL) | Gap | National decision archive unverified | — | Require a dated declaration. |
| Senegal (SN) | Decision | CONACOC via APS · [aps.sn](https://aps.sn/la-fin-du-ramadan-celebree-par-une-partie-de-la-communaute-musulmane-senegalaise/) | `SN-CONACOC` (1 / 0) | Use SN-CONACOC. Other communities observed a different day. |
| Somalia (SO) | Decision | Ministry of Endowments and Religious Affairs via SONNA · [sonna.so](https://sonna.so/en/article/somalia-declares-wednesday-18-february-2026-as-first-day-of-ramadan) | `SO` (1 / 0) | Use explicit ministry declarations. |
| Suriname (SR) | Gap | National month decision channel unverified · [gov.sr](https://gov.sr/president-santokhi-roept-op-tot-vrede-en-respect-tijdens-ied-ul-fitre/) | — | A presidential festival greeting is insufficient. |
| Syria (SY) | Decision | National crescent committee via SANA · [sana.sy](https://sana.sy/locals/2430550/) | `SY` (1 / 0) | Use the published committee decision. |
| Chad (TD) | Gap | National decision archive unverified | — | Seek the Islamic affairs council declaration. |
| Togo (TG) | Monitor | Muslim Union via Republic of Togo portal · [www.republicoftogo.com](https://www.republicoftogo.com/toutes-les-rubriques/societe/a-l-ecoute-du-croissant-lunaire) | — | Check for the actual decision. |
| Tajikistan (TJ) | Monitor | Council of Ulema via Khovar · [khovar.tj](https://khovar.tj/2015/07/idi-sajidi-fitr-ba-r-zi-uma-rost-omad/) | — | Earlier ruling example. |
| Turkmenistan (TM) | Monitor | State information service · [turkmenistan.gov.tm](https://turkmenistan.gov.tm/tk/habar/104239/oraza-bayramyny-bellemek-hem-de-milli-bahar-bayramy-mynasybetli-dync-gununi-gecirmek-hakynda-turkmenistanyn-prezidentinin-permany) | — | Check the religious date separately from moved leave days. |
| Tunisia (TN) | Decision | Mufti of the Republic via TAP · [www.tap.info.tn](https://www.tap.info.tn/fr/Portail-Politique/19836198-jeudi-19-f%C3%A9vrier) · [www.tap.info.tn](https://www.tap.info.tn/fr/Portail-Titres-de-l-actualit%C3%A9/19980984-demain-vendredi) · [www.tap.info.tn](https://www.tap.info.tn/fr/Portail-%C3%A0-la-Une-FR-top/20188078-l-a%C3%AFd-al-adha) · [www.tap.info.tn](https://www.tap.info.tn/fr/Portail-Politique/20292887-demain-mardi-1er) · [diwanalifta.pm.gov.tn](https://diwanalifta.pm.gov.tn/ar/article/blagh-5) | `TN` (4 / 0) | The Mufti's office also posts bulletins. |
| Turkiye (TR) | Calendar | Presidency of Religious Affairs, Diyanet · [vakithesaplama.diyanet.gov.tr](https://vakithesaplama.diyanet.gov.tr/dinigunler.php?yil=2026) · [vakithesaplama.diyanet.gov.tr](https://vakithesaplama.diyanet.gov.tr/icerik.php?icerik=154) | `TR` (0 / 25) | Use the national published calendar. Kept distinct from sighting decisions. |
| Uganda (UG) | Monitor | Uganda Muslim Supreme Council and other local authorities · [www.newvision.co.ug](https://www.newvision.co.ug/category/news/muslims-to-celebrate-idd-al-fitr-on-friday-NV_230131_102026) | — | New Vision is a reporting lead. Seek the original decision. |
| Uzbekistan (UZ) | Decision | Muslim Board decision recorded by the Presidency · [www.president.uz](https://www.president.uz/oz/lists/view/9019) | `UZ` (1 / 0) | The decree identifies the first day separately from leave. |
| Yemen (YE) | Decision | Ministry of Awqaf via SABA in Aden · [www.sabanew.net](https://www.sabanew.net/story/ar/143891) | `YE-ADEN` (1 / 0) | Use YE-ADEN. Other administrations can differ. |

## Additional jurisdictions and communities

| Country or area | Status | Authority or channel and evidence | Dataset ID (decisions / calendar) | Scope |
|---|---|---|---|---|
| Australia (AU) | Community | Australian National Imams Council · [anic.org.au](https://anic.org.au/category/community-news/) | — | One council among several. |
| Bosnia and Herzegovina (BA) | Community | Islamic Community · [islamskazajednica.ba](https://islamskazajednica.ba/index.php/islamska-zajednica/281-vaktija-kalendar-takvim/32427-znacajni-datumi-u-2026-godini?print=1&tmpl=component) | — | Institutional takvim. |
| Canada (CA) | Community | Hilal Committee of Metropolitan Toronto · [hilalcommittee.com](https://hilalcommittee.com/previous-announcements/) | — | Regional scope. |
| Ethiopia (ET) | Monitor | Ethiopian Islamic Affairs Supreme Council via ENA · [www.ena.et](https://www.ena.et/web/eng/w/eng_8925608) | — | Confirm the actual decision. |
| France (FR) | Community | Grande Mosquee de Paris · [www.grandemosqueedeparis.fr](https://www.grandemosqueedeparis.fr/post/communique-date-de-l-aid-al-fitr-en-france-vendredi-20-mars-2026) | — | Separate other bodies when dates differ. |
| United Kingdom (GB) | Forecast | HM Nautical Almanac Office · [assets.publishing.service.gov.uk](https://assets.publishing.service.gov.uk/media/699c45df31713b50fd49c020/Crescent_Moon_Visibility_summary_for_March_2026.pdf#page=4) | — | Government visibility forecasts are useful for observation planning only. |
| Ghana (GH) | Decision | National Chief Imam via Ghana News Agency · [gna.org.gh](https://gna.org.gh/2026/03/chief-imam-declares-friday-eid-ul-fitr/) | `GH` (1 / 0) | Use the declaration attributed to the Imam. |
| India (IN) | Monitor | Regional authorities via Akashvani · [newsonair.gov.in](https://newsonair.gov.in/eid-ul-fitr-which-marks-culmination-of-holy-month-of-ramzan-being-celebrated-in-the-country-today/) | — | The example concerns Jammu and Kashmir. Select the relevant authority by community. |
| Kenya (KE) | Monitor | Chief Kadhi and local councils · [judiciary.go.ke](https://judiciary.go.ke/kadhis-courts/) · [www.kbc.co.ke](https://www.kbc.co.ke/debate-reignited-over-date-to-mark-eid-al-adha/) | — | Announcements can differ. |
| Sri Lanka (LK) | Monitor | Department of Muslim Religious and Cultural Affairs · [muslimaffairs.gov.lk](https://muslimaffairs.gov.lk/overview/) | — | Confirm the local moon committee decision. |
| Mauritius (MU) | Community | Jummah Masjid Hilaal Committee · [jummahmasjid.org](https://jummahmasjid.org/hilaal-moonsighting) | — | Monthly community bulletins. |
| New Zealand (NZ) | Community | FIANZ · [fianz.com](https://fianz.com/faqs-moonsighting/) | — | Use the dated announcement. |
| Philippines (PH) | Monitor | Bangsamoro Darul Ifta via Philippine Information Agency · [mirror.pia.gov.ph](https://mirror.pia.gov.ph/press-releases/2023/03/22/ramadhan-in-ph-begins-march-23-says-bangsamoro-darul-ifta) | — | Distinguish a religious declaration from a national day off. |
| Singapore (SG) | Decision | Mufti and Islamic Religious Council of Singapore · [www.muis.gov.sg](https://www.muis.gov.sg/resources/media-releases/announcement-by-mufti-for-the-month-of-syawal-1447h-2026-for-singapore/) · [www.muis.gov.sg](https://www.muis.gov.sg/resources/islamic-calendar/) | `SG` (3 / 22) | Final decisions and planning calendars have separate status. |
| Thailand (TH) | Community | Sheikhul Islam announcements via Bangkok Islamic Committee · [www.islamicbangkok.or.th](https://www.islamicbangkok.or.th/2026/09/01/%E0%B8%9B%E0%B8%A3%E0%B8%B0%E0%B8%81%E0%B8%B2%E0%B8%A8%E0%B8%88%E0%B8%B8%E0%B8%AC%E0%B8%B2%E0%B8%A3%E0%B8%B2%E0%B8%8A%E0%B8%A1%E0%B8%99%E0%B8%95%E0%B8%A3%E0%B8%B5-%E0%B9%80%E0%B8%A3%E0%B8%B7%E0%B9%88%E0%B8%AD%E0%B8%87-%E0%B8%81%E0%B8%B2%E0%B8%A3%E0%B8%94%E0%B8%B9%E0%B8%94%E0%B8%A7%E0%B8%87%E0%B8%88%E0%B8%B1%E0%B8%99%E0%B8%97%E0%B8%A3%E0%B9%8C%E0%B9%80%E0%B8%9E%E0%B8%B7%E0%B9%88%E0%B8%AD%E0%B8%81%E0%B8%B3%E0%B8%AB%E0%B8%99%E0%B8%94%E0%B8%A7%E0%B8%B1%E0%B8%99%E0%B8%97%E0%B8%B5%E0%B9%88-1-%E0%B9%80%E0%B8%94%E0%B8%B7%E0%B8%AD%E0%B8%99%E0%B8%A3%E0%B8%AD%E0%B8%9A%E0%B8%B5%E0%B8%AD%E0%B8%B8%E0%B9%89%E0%B8%A5%E0%B8%AD%E0%B8%B2%E0%B9%80%E0%B8%84%E0%B8%A3-%E0%B8%AE-%E0%B8%A8-1448.html) | — | Check that the notice gives a decision. |
| Tanzania (TZ) | Monitor | BAKWATA via Daily News · [dailynews.co.tz](https://dailynews.co.tz/24229-2/) | — | Track Zanzibar separately. |
| United States (US) | Community | Fiqh Council of North America · [fiqhcouncil.org](https://fiqhcouncil.org/calendar/) | — | Calculated community calendar. No automatic nationwide selection. |
| Kosovo (XK) | Community | Islamic Community · [bislame.net](https://bislame.net/takvimi/) | — | Institutional takvim. |
| South Africa (ZA) | Community | Jamiatul Ulama South Africa · [jamiatsa.org](https://jamiatsa.org/services/hilaal.html) | — | Check the chosen council and regional scope. |
