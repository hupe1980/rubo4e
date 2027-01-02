//! Consumption from meter states.

use crate::current::{Mengeneinheit, Messwert, Messwertstatuszusatz as Zusatz, Zaehlwerk};
use rust_decimal::Decimal;
use std::ops::Range;
use time::OffsetDateTime;

/// A usable meter state.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct RegisterReading<'a> {
    /// Its index in `messwerte`.
    pub index: usize,
    /// When the meter was read.
    pub at: OffsetDateTime,
    /// The state, in the unit of the register.
    pub stand: Decimal,
    /// The `Messwert` it came from.
    pub source: &'a Messwert,
}

/// What a register counted between two instants.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Consumption {
    /// The consumption, `wandlerfaktor` included.
    pub wert: Decimal,
    /// Its unit, when the register or a reading states one.
    pub einheit: Option<Mengeneinheit>,
    /// From the first usable reading to the last. Compare it with the period you
    /// meant to bill: an unusable reading at the edge makes it shorter.
    pub range: Range<OffsetDateTime>,
}

/// Why meter states give no consumption. An index is the position in
/// `messwerte`, or that of the argument.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ConsumptionError {
    /// A consumption needs two usable readings.
    #[error("a consumption needs two usable readings, not {count}")]
    TooFewReadings {
        /// How many there are.
        count: usize,
    },
    /// A reading has no `zeitpunkt`.
    #[error("reading {index} does not say when it was taken")]
    Undated {
        /// Which reading.
        index: usize,
    },
    /// A reading after the first is marked `Z78_GERAETEWECHSEL`. Compute each
    /// meter on its own.
    #[error("the meter was exchanged at reading {index}")]
    MeterExchange {
        /// Which reading.
        index: usize,
    },
    /// A reading's unit does not convert to that of the register.
    #[error("reading {index} is in a unit that does not fit the register")]
    Unit {
        /// Which reading.
        index: usize,
    },
    /// A unit such as `KW` or `PROZENT`: the difference of two states is no
    /// consumption.
    #[error("a register in {0} does not count a consumption")]
    UnitWithoutConsumption(Mengeneinheit),
    /// The register cannot show this state: it is negative or has more digits
    /// than `vorkommastelle`.
    #[error("the register cannot show {stand} (reading {index})")]
    ExceedsRegister {
        /// Which reading.
        index: usize,
        /// The state.
        stand: Decimal,
    },
    /// Two readings of the same instant differ.
    #[error("reading {index} differs from another one of the same instant")]
    Contradiction {
        /// The later listed of the two.
        index: usize,
    },
    /// The state went down, and the reading is not marked
    /// `Z85_REALERZAEHLERUEBERLAUFGEPRUEFT`.
    #[error(
        "the register went down from {from} to {to} (reading {index}), without a checked overflow"
    )]
    Decreased {
        /// The lower reading.
        index: usize,
        /// The state before.
        from: Decimal,
        /// The state after.
        to: Decimal,
    },
    /// The register overflowed, but `vorkommastelle` does not say at what state.
    #[error("the register overflowed at reading {index}, but its number of digits is unknown")]
    UnknownCapacity {
        /// The reading after the overflow.
        index: usize,
    },
    /// The result does not fit a `Decimal`.
    #[error("the consumption is out of range")]
    Overflow,
}

impl Zaehlwerk {
    /// The state at which the register starts again from zero: `10^vorkommastelle`.
    #[must_use]
    pub fn register_capacity(&self) -> Option<Decimal> {
        let digits = u32::try_from(self.vorkommastelle?).ok()?;
        // `Decimal::from(u128)` panics out of range, so the fallible one.
        #[allow(clippy::unnecessary_fallible_conversions)]
        Decimal::try_from(10u128.checked_pow(digits)?).ok()
    }

    /// The usable readings in order of time, in the unit of the register or else
    /// of the first reading.
    ///
    /// Readings without a number, or with a status such as `FEHLT`, are left out.
    ///
    /// # Errors
    ///
    /// [`Undated`](ConsumptionError::Undated), [`Unit`](ConsumptionError::Unit) or
    /// [`Overflow`](ConsumptionError::Overflow).
    pub fn readings(&self) -> Result<Vec<RegisterReading<'_>>, ConsumptionError> {
        let messwerte = self.messwerte.iter().flatten().enumerate();
        Ok(self.resolve(messwerte)?.0)
    }

    /// The consumption over all readings: the sum of the differences, times
    /// `wandlerfaktor` (1 if absent).
    ///
    /// A register that went down has either overflowed or been misread. Only a
    /// reading marked `Z85_REALERZAEHLERUEBERLAUFGEPRUEFT` counts as an overflow.
    ///
    /// # Errors
    ///
    /// A [`ConsumptionError`] naming the reading.
    ///
    /// ```
    /// use rubo4e::current::{Menge, Messwert, Messwertstatuszusatz, Zaehlwerk};
    /// use rubo4e::timeseries::ConsumptionError;
    /// use rust_decimal::Decimal;
    /// use time::{macros::datetime, OffsetDateTime};
    ///
    /// fn reading(at: OffsetDateTime, stand: i64) -> Messwert {
    ///     Messwert {
    ///         zeitpunkt: Some(at),
    ///         wert: Some(Menge { wert: Some(Decimal::from(stand)), ..Default::default() }),
    ///         ..Default::default()
    ///     }
    /// }
    ///
    /// let mut register = Zaehlwerk {
    ///     vorkommastelle: Some(6),
    ///     wandlerfaktor: Some(Decimal::from(40)),
    ///     messwerte: Some(vec![
    ///         reading(datetime!(2026-01-01 00:00 +01:00), 999_998),
    ///         reading(datetime!(2026-02-01 00:00 +01:00), 12),
    ///     ]),
    ///     ..Default::default()
    /// };
    /// assert!(matches!(register.consumption(), Err(ConsumptionError::Decreased { .. })));
    ///
    /// // Someone checked: the register ran over. 14 steps × 40.
    /// register.messwerte.as_mut().unwrap()[1].messwertstatuszusatz =
    ///     Some(Messwertstatuszusatz::Z85Realerzaehlerueberlaufgeprueft);
    /// assert_eq!(register.consumption()?.wert, Decimal::from(560));
    /// # Ok::<(), ConsumptionError>(())
    /// ```
    pub fn consumption(&self) -> Result<Consumption, ConsumptionError> {
        self.consume(self.messwerte.iter().flatten())
    }

    /// The consumption between two readings, by the rules of
    /// [`consumption`](Self::consumption).
    ///
    /// # Errors
    ///
    /// A [`ConsumptionError`]; its index is `0` for `from` and `1` for `to`.
    pub fn consumption_between(
        &self,
        from: &Messwert,
        to: &Messwert,
    ) -> Result<Consumption, ConsumptionError> {
        self.consume([from, to])
    }

    fn consume<'a>(
        &self,
        messwerte: impl IntoIterator<Item = &'a Messwert, IntoIter: Clone>,
    ) -> Result<Consumption, ConsumptionError> {
        let messwerte = messwerte.into_iter().enumerate();
        refuse_exchange(messwerte.clone())?;
        let (readings, einheit) = self.resolve(messwerte)?;
        if let Some(unit) = einheit.as_ref().filter(|unit| !unit.is_extensive()) {
            return Err(ConsumptionError::UnitWithoutConsumption(unit.clone()));
        }
        let [first, .., last] = readings.as_slice() else {
            return Err(ConsumptionError::TooFewReadings {
                count: readings.len(),
            });
        };
        let capacity = self.register_capacity();
        for r in &readings {
            if r.stand.is_sign_negative() && !r.stand.is_zero()
                || capacity.is_some_and(|c| r.stand >= c)
            {
                return Err(ConsumptionError::ExceedsRegister {
                    index: r.index,
                    stand: r.stand,
                });
            }
        }

        let mut steps = Decimal::ZERO;
        for pair in readings.windows(2) {
            let (from, to) = (&pair[0], &pair[1]);
            let index = to.index;
            if from.at == to.at && from.stand != to.stand {
                return Err(ConsumptionError::Contradiction { index });
            }
            let mut step = to
                .stand
                .checked_sub(from.stand)
                .ok_or(ConsumptionError::Overflow)?;
            if to.stand < from.stand {
                let checked = to.source.messwertstatuszusatz
                    == Some(Zusatz::Z85Realerzaehlerueberlaufgeprueft);
                if !checked {
                    return Err(ConsumptionError::Decreased {
                        index,
                        from: from.stand,
                        to: to.stand,
                    });
                }
                let capacity = capacity.ok_or(ConsumptionError::UnknownCapacity { index })?;
                step = step
                    .checked_add(capacity)
                    .ok_or(ConsumptionError::Overflow)?;
            }
            steps = steps.checked_add(step).ok_or(ConsumptionError::Overflow)?;
        }
        Ok(Consumption {
            wert: steps
                .checked_mul(self.wandlerfaktor.unwrap_or(Decimal::ONE))
                .ok_or(ConsumptionError::Overflow)?,
            einheit,
            range: first.at..last.at,
        })
    }

    /// Sorts the readings by time, drops the unusable ones and converts the rest
    /// to one unit. Also gives that unit.
    fn resolve<'a>(
        &self,
        messwerte: impl Iterator<Item = (usize, &'a Messwert)>,
    ) -> Result<(Vec<RegisterReading<'a>>, Option<Mengeneinheit>), ConsumptionError> {
        let mut dated = Vec::new();
        for (index, source) in messwerte {
            match source.zeitpunkt {
                Some(at) => dated.push((at, index, source)),
                None if usable(source).is_some() => {
                    return Err(ConsumptionError::Undated { index });
                }
                None => {}
            }
        }
        dated.sort_by_key(|(at, ..)| *at);

        let mut einheit = self.einheit.as_ref();
        let mut readings = Vec::with_capacity(dated.len());
        for (at, index, source) in dated {
            let Some((stand, unit)) = usable(source) else {
                continue;
            };
            einheit = einheit.or(unit);
            let stand = match (unit, einheit) {
                (Some(from), Some(to)) if from != to => {
                    let (n, d) = from.ratio_to(to).ok_or(ConsumptionError::Unit { index })?;
                    stand
                        .checked_mul(n)
                        .and_then(|s| s.checked_div(d))
                        .ok_or(ConsumptionError::Overflow)?
                }
                _ => stand,
            };
            readings.push(RegisterReading {
                index,
                at,
                stand,
                source,
            });
        }
        Ok((readings, einheit.cloned()))
    }
}

/// The state and its unit, unless there is no number or the status rules it out.
fn usable(reading: &Messwert) -> Option<(Decimal, Option<&Mengeneinheit>)> {
    let menge = reading.wert.as_ref()?;
    let status = reading.messwertstatus.as_ref();
    super::is_usable(menge.wert.as_ref(), status)
        .then_some(menge.wert)?
        .map(|stand| (stand, menge.einheit.as_ref()))
}

fn is_exchange(reading: &Messwert) -> bool {
    reading.messwertstatuszusatz == Some(Zusatz::Z78Geraetewechsel)
}

/// An exchange counts on any reading, usable or not, except the first in time:
/// there it only says that this meter is new.
fn refuse_exchange<'a>(
    messwerte: impl Iterator<Item = (usize, &'a Messwert)> + Clone,
) -> Result<(), ConsumptionError> {
    let first = messwerte.clone().filter_map(|(_, m)| m.zeitpunkt).min();
    let mut seen_first = false;
    for (index, m) in messwerte {
        let is_first = m.zeitpunkt.is_some() && m.zeitpunkt == first && !seen_first;
        seen_first |= is_first;
        if is_exchange(m) && !is_first {
            return Err(ConsumptionError::MeterExchange { index });
        }
    }
    Ok(())
}
