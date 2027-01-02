+++
title = "Time Series & Units"
description = "Total and audit a BO4E Lastgang or Zeitreihe in Rust: kW to kWh, gaps and overlaps, days of 23 and 25 hours, and meter register overflow."
weight = 45
+++

```rust
use rubo4e::timeseries::{Bo4eTimeSeries, german_midnight};

// How much energy did this Lastgang deliver in January?
let january = german_midnight(date!(2026-01-01))..german_midnight(date!(2026-02-01));
let (menge, einheit) = lastgang.total_over(january)?;   // kW become kWh
```

The answer is complete or it is an error. A gap, a reading marked `FEHLT`, two
readings for the same quarter-hour: each is a `TotalError` that names the
interval.

BO4E carries readings over time in **two** shapes:

| Shape | Carried by | Each entry is | Read with |
|---|---|---|---|
| **Interval series** | `Lastgang`, `Zeitreihe` | a value **over** a `Zeitraum` | `Bo4eTimeSeries` |
| **Register** | `Zaehlwerk` | the meter's state **at** an instant | `Zaehlwerk::consumption` |

Modules: [`rubo4e::timeseries`](https://docs.rs/rubo4e/latest/rubo4e/timeseries/)
and [`rubo4e::units`](https://docs.rs/rubo4e/latest/rubo4e/units/).

## The total

```rust
lastgang.total()?;               // over the span of its own entries
lastgang.total_over(period)?;    // over the period you expect
```

What `total` does depends on the unit, so you never choose:

| Values in | Total |
|---|---|
| an energy, a volume, a count, a time (`KWH`, `KUBIKMETER`, `STUECK`, `STUNDE`) | their sum |
| a power (`KW`, `MW`, `KVAR`) | each value times its interval, in the matching energy unit |
| anything else (`PROZENT`, `HZ`) | `TotalError::UnitWithoutTotal` |

A series cannot tell that its last day is missing. `total()` only looks at the span
from the first entry to the last, so pass the period when you know it.

| `TotalError` | |
|---|---|
| `Empty`, `NoUnit` | nothing to add, or no unit to add it in |
| `EmptyPeriod` | the period does not end after it starts |
| `PeakValues` | `messart` is `MAXIMALWERT`: peaks do not add up |
| `Unplaced { index, reason }` | an entry without a usable `zeitraum` |
| `Unusable { index, range }` | no number, or a status such as `FEHLT` |
| `Missing(range)`, `Overlapping(range)` | nothing, or more than one entry, covers this stretch |
| `CrossesPeriod { index, range }` | an entry lies partly outside the period |
| `Overflow` | out of range for a `Decimal` |

A `Zeitreihe` whose entries have no status takes it from its `wertherkunft`.

### Days of 23 and 25 hours

A German day starts at midnight legal time, and twice a year it is not 24 hours
long. `german_midnight(date)` and `gas_day_start(date)` (06:00) give the right
instant, without a time-zone database:

```rust
let day = german_midnight(date!(2026-10-25))..german_midnight(date!(2026-10-26));
assert_eq!(day.end - day.start, time::Duration::hours(25));
```

## The interval a `Zeitreihenwert` states

A quarter-hour uses all four fields of its `Zeitraum`:

```json
{
  "wert": "400.0",
  "zeitraum": {
    "startdatum": "2026-01-01", "startuhrzeit": "00:00:00+01:00",
    "enddatum":   "2026-01-01", "enduhrzeit":   "00:15:00+01:00"
  }
}
```

The schema states for each pair whether the end belongs to it:

| Pair | Convention |
|---|---|
| `startdatum` / `enddatum` | `[start, end]` — **closed** |
| `startuhrzeit` / `enduhrzeit` | `[start, end)` — **half-open** |
| all four together (an instant range) | `[start, end)` — **half-open** |

So `as_instant_range()` returns a `Range`, not a `RangeInclusive`: consecutive
quarter-hours abut without overlapping.

```rust
use rubo4e::current::Zeitraum;
use time::macros::datetime;

let start = datetime!(2026-01-01 00:00 +01:00);
let slot_end = start + time::Duration::minutes(15);
let slot = Zeitraum::from_instants(start, slot_end);

assert_eq!(slot.startuhrzeit.as_deref(), Some("00:00:00+01:00"));
assert_eq!(slot.contains_instant(start), Some(true));                     // inclusive
assert_eq!(slot.contains_instant(slot_end), Some(false));                 // exclusive
assert_eq!(slot.instant_duration(), Some(Ok(time::Duration::minutes(15))));
```

### The date accessors read the date pair, and only that

`as_inclusive_range()`, `contains()` and `whole_days()` answer about **whole days**,
also when the `Zeitraum` states times: a 15-minute slot has `whole_days() == Some(1)`.
Tell the two apart with `is_instant_range()`:

```rust
if z.is_instant_range() {
    let range = z.as_instant_range().unwrap()?;   // Range<OffsetDateTime>, half-open
} else {
    let range = z.as_inclusive_range();           // Option<RangeInclusive<Date>>, closed
}
```

### The offset is not optional here

`start_instant()` fails with `ZeitpunktError::MissingOffset` when the time of day
carries no UTC offset: a wall-clock reading is not a moment, and Germany changes
offset twice a year.

Because the offset travels with each boundary, slots written in different offsets
land on one timeline: `01:30+02:00` and `00:30+01:00` are the same instant, and
the audit below reports them as an overlap rather than as two adjacent slots.

`contains_instant()` reads an absent bound as open on that side. It answers `None`
when the `Zeitraum` does not say: no bound is an instant, or one is incomplete or
unreadable. `as_instant_range()` has the reason.

## Auditing a series

When the total is an error, or the quality itself is the question, `audit()` lists
everything at once:

```rust
let report = lastgang.audit();

report.period;         // Option<Range<OffsetDateTime>>: the span audited
report.covered;        // Duration covered, an overlap counted once
report.gaps;           // Vec<Range<..>>: stretches nothing covers
report.overlaps;       // Vec<Range<..>>: stretches more than one entry covers
report.unplaced;       // entries with no place on the timeline, each with a reason
report.wrong_length;   // indices whose length is not zeitIntervallLaenge
report.unusable;       // indices without a usable value
report.out_of_order;   // the entries are not in ascending order

report.is_complete();      // the timeline is covered exactly once
report.is_usable();        // …and every entry has a usable value
report.coverage_ratio();   // Option<f64> in 0.0 ..= 1.0
report.missing();          // total length of the gaps
```

A `zeitIntervallLaenge` of a day or a month is compared by calendar, so a day of 25
hours and a February are not `wrong_length`.

**`audit()` measures the series against itself.** A series missing its whole last
day looks complete that way, so pass the period it was *supposed* to cover:

```rust
let day = lastgang.audit_over(german_midnight(date)..german_midnight(next_day));
```

Entries outside the reference are clipped where they overlap it and ignored where
they do not, so an extra day at the front cannot mask a missing day at the back.

### Two questions, two answers

`is_complete()` is about the **timeline**. A reading with the status `FEHLT` still
occupies its slot:

```rust
assert!(report.is_complete());     // no hole in the timeline
assert_eq!(report.unusable, [1]);  // …but this slot says FEHLT
assert!(!report.is_usable());      // so it is not data
```

Every `Messwertstatus` is exactly one of these:

| Predicate | Variants |
|---|---|
| `is_measured()` | `ABGELESEN` |
| `is_substitute()` | `ERSATZWERT`, `VORSCHLAGSWERT`, `PROGNOSEWERT`, `VORLAEUFIGERWERT`, `ENERGIEMENGESUMMIERT`, `ANGABE_FUER_LIEFERSCHEIN` |
| `!is_usable()` | `FEHLT`, `NICHT_VERWENDBAR`, and the `Unknown` catch-all |

The audit only refuses the third group; whether an `ERSATZWERT` is good enough is
your call.

### `audit()` is not `validate()`

BO4E does not ask for a series without gaps, so [`.validate()`](@/docs/validation.md)
does not look for them.

## Units have dimensions

`Mengeneinheit` is one list of energies, powers, volumes, durations and more.
`rubo4e::units` says which convert into each other:

```rust
use rubo4e::units::Dimension;
use rubo4e::current::Mengeneinheit;

Mengeneinheit::Kwh.dimension();        // Some(Dimension::Energy)
Mengeneinheit::Kw.dimension();         // Some(Dimension::Power)

Mengeneinheit::Mwh.conversion_factor(&Mengeneinheit::Kwh);  // Some(1000)
Mengeneinheit::Kwh.conversion_factor(&Mengeneinheit::Kw);   // None: another dimension
```

| Dimension | Units | Base |
|---|---|---|
| `Energy` | `WH`, `KWH`, `MWH` | `WH` |
| `Power` | `W`, `KW`, `MW` | `W` |
| `ReactiveEnergy` | `VARH`, `KVARH` | `VARH` |
| `ReactivePower` | `VAR`, `KVAR` | `VAR` |
| `Volume` | `KUBIKMETER` | `KUBIKMETER` |
| `Time` | `SEKUNDE` … `JAHR` | `SEKUNDE` |
| `Count` | `STUECK` | `STUECK` |
| `Ratio` | `PROZENT` | `PROZENT` |
| `Frequency` | `HZ` | `HZ` |
| `EnergyPerTemperature` | `KWHK` (kWh/K) | `KWHK` |
| `Dimensionless` | `DIMENSIONSLOS` | `DIMENSIONSLOS` |

### Calendar units convert only among themselves

A year is 12 months, so `JAHR`, `HALBJAHR`, `QUARTAL` and `MONAT` convert into each
other. None of them converts into days or seconds: that needs a start date, which a
`Menge` does not carry. `is_calendar()` names the four.

### Convert through the base unit, not by a scalar

`conversion_factor` returns a `Decimal`, and `SEKUNDE → MINUTE` is `1/60`, which
has no exact decimal form. Multiplying by the rounded value leaves 120 seconds as
`2.000…004` minutes. `Menge::convert_to` scales up then down instead, in one
multiply and one divide, and lands on `2`:

```rust
let two_minutes = Menge { wert: Some(dec!(120)), einheit: Some(Mengeneinheit::Sekunde), ..d() }
    .convert_to(Mengeneinheit::Minute)
    .unwrap();
assert_eq!(two_minutes.wert, Some(dec!(2)));
```

For a single quantity the step from power to energy is on `Menge`:

```rust
let load = Menge { wert: Some(dec!(400)), einheit: Some(Mengeneinheit::Kw), ..d() };
let energy = load.energy_over(time::Duration::minutes(15)).unwrap();
assert_eq!(energy.wert, Some(dec!(100)));                 // 100 kWh
assert_eq!(energy.einheit, Some(Mengeneinheit::Kwh));
```

## One reading

`intervals()` walks a `Lastgang` or a `Zeitreihe` as `IntervalReading`s, each with its
`range`, `wert`, `einheit`, `status` and `messart`. An `Energiemenge` is one reading:
`energiemenge.interval()`. `reading.quantity()` is what it adds to a total, so it is
`None` for a peak.

```rust
for reading in lastgang.intervals() {
    println!("{} {:?}", reading.range.start, reading.quantity());
}
```

The other direction builds a series:

```rust
let readings = (0..4).map(|i| {
    let from = start + time::Duration::minutes(15 * i);
    IntervalReading::new(
        from..from + time::Duration::minutes(15),
        Some(dec!(100)),
        Some(Mengeneinheit::Kwh),
    )
    .with_status(Messwertstatus::Abgelesen)
});
let zeitreihe = Zeitreihe::from_intervals(readings)?;
```

Readings in MWh and kWh are brought to the unit of the first one. Readings that do
not belong together are a `SeriesError`: kWh and m³, two registers, or peaks among
means. So is an interval that does not end after it starts.
`Lastgang::from_intervals` takes the `zeitIntervallLaenge` first, because it cannot
be told from readings that may have gaps.

## Registers

A `Zaehlwerk` holds `Messwert`s: states of a meter, not quantities.

```rust
let verbrauch = zaehlwerk.consumption()?;      // first to last reading
verbrauch.wert;                                // difference × wandlerfaktor
verbrauch.range;                               // from when to when

zaehlwerk.consumption_between(&from, &to)?;    // two readings of your choice
```

| `ConsumptionError` | |
|---|---|
| `TooFewReadings` | a consumption needs two |
| `Undated` | a reading does not say when it was taken |
| `Decreased` | the state went down, and nobody checked why |
| `UnknownCapacity` | the register ran over, but `vorkommastelle` is missing |
| `MeterExchange` | `Z78_GERAETEWECHSEL`: compute each meter on its own |
| `ExceedsRegister` | more digits than the register has, or a negative state |
| `Contradiction` | two different states at one instant |
| `Unit`, `Overflow` | a unit that does not fit, or a result out of range |
| `UnitWithoutConsumption` | a unit such as `KW`: the difference of two states is not a consumption |

A six-digit register going from `999998` to `12` may have run over, or someone may
have misread it. rubo4e counts it as an overflow only if the reading is marked
`Z85_REALERZAEHLERUEBERLAUFGEPRUEFT`. Without the mark it is `Decreased`.

Readings marked `FEHLT` or `NICHT_VERWENDBAR` are left out, so compare
`verbrauch.range` with the period you expect.

## Feature gates

| | Needs |
|---|---|
| `Dimension`, `dimension()`, `is_extensive()` | `versioned` |
| `conversion_factor`, `Menge::convert_to` | `versioned`, `decimal` |
| `intervals`, `audit`, `german_midnight` | `versioned`, `time` |
| `total`, `from_intervals`, `consumption`, `energy_over` | `versioned`, `time`, `decimal` |

An audit of a year of quarter-hours takes a few milliseconds
(`cargo bench --bench timeseries_perf --all-features`). `Bo4eTimeSeries` is not
sealed: implement `werte` and `einheit` for your own type, and the rest follows.
