//! Serde glue for `Option<time::Date>` fields: `"YYYY-MM-DD"` or `null`.

use time::{Date, Month};

/// Reads exactly `YYYY-MM-DD`. The `time` crate's own parser also takes signed
/// years, which JSON Schema's `format: "date"` does not.
fn parse(s: &str) -> Option<Date> {
    let b: &[u8; 10] = s.as_bytes().try_into().ok()?;
    if b[4] != b'-' || b[7] != b'-' {
        return None;
    }
    let number = |digits: &[u8]| {
        digits.iter().try_fold(0u16, |n, d| {
            d.is_ascii_digit().then(|| n * 10 + u16::from(d - b'0'))
        })
    };
    let month = Month::try_from(u8::try_from(number(&b[5..7])?).ok()?).ok()?;
    let day = u8::try_from(number(&b[8..])?).ok()?;
    Date::from_calendar_date(i32::from(number(&b[..4])?), month, day).ok()
}

pub fn serialize<S: serde::Serializer>(date: &Option<Date>, s: S) -> Result<S::Ok, S::Error> {
    match date {
        None => s.serialize_none(),
        Some(d) if (0..=9999).contains(&d.year()) => s.collect_str(&format_args!(
            "{:04}-{:02}-{:02}",
            d.year(),
            u8::from(d.month()),
            d.day()
        )),
        Some(_) => Err(serde::ser::Error::custom(
            "the year is not within 0 to 9999",
        )),
    }
}

pub fn deserialize<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Date>, D::Error> {
    struct Visitor;
    impl<'de> serde::de::Visitor<'de> for Visitor {
        type Value = Option<Date>;
        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("a date (YYYY-MM-DD) or null")
        }
        fn visit_none<E>(self) -> Result<Option<Date>, E> {
            Ok(None)
        }
        fn visit_unit<E>(self) -> Result<Option<Date>, E> {
            Ok(None)
        }
        fn visit_some<D: serde::Deserializer<'de>>(self, d: D) -> Result<Option<Date>, D::Error> {
            d.deserialize_str(self)
        }
        fn visit_str<E: serde::de::Error>(self, s: &str) -> Result<Option<Date>, E> {
            parse(s)
                .map(Some)
                .ok_or_else(|| E::invalid_value(serde::de::Unexpected::Str(s), &self))
        }
    }
    d.deserialize_option(Visitor)
}

#[cfg(test)]
mod tests {
    use super::parse;
    use time::macros::date;

    #[test]
    fn dates_are_written_as_they_are_read() {
        #[derive(serde::Serialize, serde::Deserialize, PartialEq, Debug)]
        struct Holder(#[serde(with = "super")] Option<time::Date>);
        for (json, date) in [
            ("\"2025-06-15\"", Some(date!(2025 - 06 - 15))),
            ("\"0001-01-01\"", Some(date!(0001 - 01 - 01))),
            ("null", None),
        ] {
            assert_eq!(serde_json::from_str::<Holder>(json).unwrap(), Holder(date));
            assert_eq!(serde_json::to_string(&Holder(date)).unwrap(), json);
        }
    }

    #[test]
    fn only_the_calendar_form_is_a_date() {
        assert_eq!(parse("2026-02-28"), Some(date!(2026 - 02 - 28)));
        for bad in [
            "",
            "2026-02-29",
            "2026-13-01",
            "2026-00-01",
            "+2026-01-01",
            "-026-01-01",
            "2026-1-01",
            "20260101",
            "2026-01-01T00:00:00Z",
            "2026-01-0١",
            " 2026-01-0",
        ] {
            assert_eq!(parse(bad), None, "{bad}");
        }
    }
}
