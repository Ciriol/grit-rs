//! Date helpers — re-exported from `mirt_core::date`.

pub use mirt_core::date::scale::{Scale, Stamp};
pub use mirt_core::date::*;

/// Today's date as `YYYY-MM-DD`, with an explicit UTC fallback for
/// infallible UI boundaries.
///
/// mirt-core 0.18 makes `today()` fallible when the OS cannot provide a local
/// offset. Interactive callers that used grit's old infallible helper can use
/// this function to retain the former UTC fallback without hiding the error
/// from callers that want the fallible `today()` API.
pub fn today_or_utc() -> String {
    mirt_core::date::today().unwrap_or_else(|_| {
        mirt_core::date::format_date(&OffsetDateTime::now_utc().date()).unwrap_or_default()
    })
}

/// Parse a bounded calendar stamp or a sub-day instant supported by grit.
///
/// Deep-time and open/approximate GEDCOM ranges are deliberately rejected:
/// agenda projection and start/end ordering need finite calendar bounds.
pub fn parse_stamp(value: &str) -> Option<Stamp> {
    let stamp = Stamp::parse(value)?;
    match &stamp {
        Stamp::Day {
            scale: Scale::Day | Scale::Week | Scale::Year,
            range,
        } if !range.approx && range.start.is_some() && range.end.is_some() => Some(stamp),
        Stamp::Instant { .. } => Some(stamp),
        _ => None,
    }
}

/// Whether a stamp represents a sub-day instant rather than a calendar range.
pub fn is_instant_stamp(stamp: &Stamp) -> bool {
    matches!(stamp, Stamp::Instant { .. })
}

/// Inclusive calendar-day bounds of a supported stamp.
///
/// Years, ISO weeks and instants retain their full bounds; this is the
/// projection used by agenda/calendar views without inventing finer precision
/// in the stored node name.
pub fn stamp_day_bounds(stamp: &Stamp) -> Option<(Date, Date)> {
    match stamp {
        Stamp::Day { range, .. } => Some((range.start?, range.end?)),
        Stamp::Instant { start, end, .. } => Some((start.date(), end.date())),
        Stamp::Deep { .. } => None,
    }
}

/// Inclusive calendar-day bounds formatted as `YYYY-MM-DD`.
pub fn stamp_day_names(stamp: &Stamp) -> Option<(String, String)> {
    let (start, end) = stamp_day_bounds(stamp)?;
    Some((format_date(&start).ok()?, format_date(&end).ok()?))
}

/// Exact `YYYY-MM-DD` value when the stamp has day precision.
pub fn stamp_exact_day(stamp: &Stamp) -> Option<String> {
    let Stamp::Day {
        scale: Scale::Day,
        range,
    } = stamp
    else {
        return None;
    };
    let start = range.start?;
    if range.end != Some(start) {
        return None;
    }
    format_date(&start).ok()
}

/// Start and end of a sub-day instant stamp.
pub fn stamp_instant_bounds(stamp: &Stamp) -> Option<(OffsetDateTime, OffsetDateTime)> {
    match stamp {
        Stamp::Instant { start, end, .. } => Some((*start, *end)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flexible_stamps_keep_finite_calendar_bounds() {
        let year = parse_stamp("2026").expect("year stamp");
        assert_eq!(
            stamp_day_names(&year),
            Some(("2026-01-01".into(), "2026-12-31".into()))
        );
        let week = parse_stamp("2026-W03").expect("week stamp");
        assert_eq!(
            stamp_day_names(&week),
            Some(("2026-01-12".into(), "2026-01-18".into()))
        );
        let instant = parse_stamp("2026-01-15T14:30").expect("instant stamp");
        assert!(is_instant_stamp(&instant));
        assert_eq!(
            stamp_day_names(&instant),
            Some(("2026-01-15".into(), "2026-01-15".into()))
        );
        assert_eq!(stamp_exact_day(&instant), None);
        assert_eq!(
            stamp_exact_day(&parse_stamp("2026-01-15").expect("day stamp")),
            Some("2026-01-15".into())
        );
        assert!(parse_stamp("65 Ma").is_none());
        assert!(parse_stamp("AFT 2026").is_none());
    }
}
