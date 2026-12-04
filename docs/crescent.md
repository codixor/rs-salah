# Evening crescent visibility

Select an observing site, IANA time zone and policy explicitly. An IP estimate can suggest a location. A community may follow a different observatory or a national ruling. Use `announced_eid` when a notification must require a final declaration.

## Calculation

1. Use the same elevation-adjusted solar sunset as the Hijri clock. Ignore prayer rounding and offsets. UTC approximates UT1. The [Espenak–Meeus polynomials](https://eclipse.gsfc.nasa.gov/SEcat5/deltatpoly.html) approximate TT minus UT for the orbital calculations.
2. Evaluate the Moon's longitude, latitude and distance with the periodic terms and corrections in Meeus, *Astronomical Algorithms*, second edition, chapter 47. Use the existing chapter 25 solar model. Apply nutation and true obliquity, rotate to the equatorial frame, and subtract the WGS84 observer vector for topocentric quantities. Solar parallax uses a mean distance of one astronomical unit.
3. Find geocentric conjunction by solving the difference of apparent ecliptic longitudes. Consider waxing evenings before first quarter. A Moon already below the apparent horizon has no observing window. Search the following 24 hours for the first downward upper-limb crossing in ten-minute brackets, then bisect. The crossing includes 34 arcminutes of nominal refraction, variable lunar radius and horizon dip. A very brief grazing event can escape the brackets.
4. Evaluate both models at sunset plus four ninths of the sunset-to-moonset interval. Use airless centre altitudes for both scores. Return the times rounded to seconds. Model uncertainty exceeds that numerical resolution.
5. [Yallop, NAO Technical Note 69](https://www.icoproject.org/pdf/yallop_1997.pdf), equations 3.8–3.10 and 6.1, uses geocentric arc of vision and the corrected lunar semidiameter with geocentric elongation. [Odeh, Experimental Astronomy 18](https://www.al-habib.info/kalender-islam/crescent_moon_visibility_odeh_2006.pdf), equation 2, uses topocentric arc of vision, angular radius and elongation. Both widths are in arcminutes. Both altitude differences are in degrees. Apply the published inequalities at full precision. The reported minimum elongations of individual sightings do not add another cutoff to the published scores.

| Policy | Qualifying classes |
|---|---|
| Yallop unaided | A, B |
| Yallop optical | A through D |
| Odeh unaided | A |
| Odeh optical | A through C |

These policies are application choices. Odeh B includes possible unaided sightings. The conservative unaided policy excludes B. Call `crescent::forecast` directly to inspect both scores and apply a different threshold. A visible window only means sunset precedes moonset. Clouds, terrain, haze, equipment and observer experience affect actual sightings.

## Building a calendar

`with_visibility` returns a new calendar for one AH year plus the adjacent month boundaries. It keeps all recorded starts, discards any previous site projection and scans from four days before each missing civil start through three days after. The first qualifying evening proposes the next Gregorian daytime. Known starts and earlier projections constrain each month to 29 or 30 days. `adjusted` flags a constrained prediction. If no usable window is found, the civil fallback remains estimated. A missing sunset stops that month's search. The solar engine covers 1900 through 2200, including the required surrounding evenings.

For day 30 the next boundary matters too. The result uses the weaker evidence. An authority decision always outranks an estimate. A timetable stays provisional. Load a fresh trusted snapshot before projecting again. The crate never turns a visibility score into a confirmed Eid.

## Reference checks

| Independent reference | Published | Local result |
|---|---:|---:|
| Yallop table 4, record 270, 28 August 1984 | q 2.143 | 2.1413, A |
| Odeh table VI, record 234, 28 April 1987 | V 5.37 | 5.3673, B |
| Odeh record 234, topocentric arc of vision | 10.8° | 10.7913° |

Tests also cover Meeus example 47.a, the January 1996 conjunction in Odeh section 7.1, exact class boundaries, solar polar conditions, authority precedence and conversion continuity. These samples check the implementation. They cannot establish worldwide sighting accuracy.
