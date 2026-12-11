use chrono::{Datelike, Duration, Local, NaiveDateTime, TimeZone, Timelike};

pub(crate) const GRACE: i64 = 30 * 60;
pub(crate) const OFFSETS: [i64; 3] = [300, 900, 1800];

pub(crate) fn next_slot(weekdays: u8, anchor: i64, after: i64) -> Option<i64> {
    if weekdays == 0 {
        return None;
    }
    let time = Local.timestamp_opt(anchor, 0).single()?.time();
    let current = Local.timestamp_opt(after, 0).single()?;
    for days in 0..=7 {
        let day = current
            .date_naive()
            .checked_add_signed(Duration::days(days))?;
        if weekdays & (1 << day.weekday().num_days_from_monday()) == 0 {
            continue;
        }
        let next = resolve_wall(&Local, day.and_time(time))?;
        if next > after {
            return Some(next);
        }
    }
    None
}

fn resolve_wall<T: TimeZone>(zone: &T, nominal: NaiveDateTime) -> Option<i64> {
    // Choose the earlier instant in an overlap, and the first valid minute in a gap.
    let minute = nominal.with_second(0)?;
    for offset in 0..=180 {
        let candidate = if offset == 0 {
            nominal
        } else {
            minute.checked_add_signed(Duration::minutes(offset))?
        };
        if let Some(at) = zone.from_local_datetime(&candidate).earliest() {
            return Some(at.timestamp());
        }
    }
    None
}

pub(crate) fn quiet(settings: &crate::Settings, now: i64) -> bool {
    let Some(at) = Local.timestamp_opt(now, 0).single() else {
        return false;
    };
    let minute = (at.hour() * 60 + at.minute()) as u16;
    let mut day = at.weekday().num_days_from_monday();
    let (start, end) = (settings.quiet_start, settings.quiet_end);
    let inside = if start <= end {
        minute >= start && minute < end
    } else if minute < end {
        day = (day + 6) % 7;
        true
    } else {
        minute >= start
    };
    inside && settings.quiet_days & (1 << day) != 0
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{FixedOffset, LocalResult};

    #[derive(Clone)]
    struct TransitionZone;

    impl TimeZone for TransitionZone {
        type Offset = FixedOffset;

        fn from_offset(_: &Self::Offset) -> Self {
            Self
        }

        fn offset_from_local_date(&self, day: &chrono::NaiveDate) -> LocalResult<Self::Offset> {
            self.offset_from_local_datetime(&day.and_hms_opt(0, 0, 0).unwrap())
        }

        fn offset_from_local_datetime(&self, date: &NaiveDateTime) -> LocalResult<Self::Offset> {
            let earlier = FixedOffset::west_opt(4 * 3600).unwrap();
            let later = FixedOffset::west_opt(5 * 3600).unwrap();
            match (date.month(), date.hour()) {
                (3, 2) => LocalResult::None,
                (11, 1) => LocalResult::Ambiguous(earlier, later),
                _ => LocalResult::Single(earlier),
            }
        }

        fn offset_from_utc_date(&self, _: &chrono::NaiveDate) -> Self::Offset {
            FixedOffset::west_opt(4 * 3600).unwrap()
        }
        fn offset_from_utc_datetime(&self, _: &NaiveDateTime) -> Self::Offset {
            FixedOffset::west_opt(4 * 3600).unwrap()
        }
    }

    #[test]
    fn gaps_advance_to_first_valid_minute_and_overlaps_choose_earlier_instant() {
        let date = |month, day, hour, minute| {
            chrono::NaiveDate::from_ymd_opt(2026, month, day)
                .unwrap()
                .and_hms_opt(hour, minute, 0)
                .unwrap()
        };
        assert_eq!(
            resolve_wall(&TransitionZone, date(3, 8, 2, 30)),
            Some(date(3, 8, 7, 0).and_utc().timestamp())
        );
        assert_eq!(
            resolve_wall(&TransitionZone, date(11, 1, 1, 30)),
            Some(date(11, 1, 5, 30).and_utc().timestamp())
        );
    }
}
