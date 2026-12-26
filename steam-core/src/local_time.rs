use steam_kit::util::local_offset_at;

// ! The offset is resolved for the instant itself, not for now, by refining a first UTC guess.
pub fn local_wall_clock_to_unix(wall_clock: time::PrimitiveDateTime) -> i64 {
    let guess = wall_clock.assume_utc().unix_timestamp();
    let offset = local_offset_at(guess);
    let refined = wall_clock.assume_offset(offset).unix_timestamp();
    wall_clock
        .assume_offset(local_offset_at(refined))
        .unix_timestamp()
}

pub fn local_date(timestamp: i64) -> time::Date {
    time::OffsetDateTime::from_unix_timestamp(timestamp)
        .unwrap_or(time::OffsetDateTime::UNIX_EPOCH)
        .to_offset(local_offset_at(timestamp))
        .date()
}

// ! Some zones change their clocks at midnight: 00:00 may not exist,
// or read as 23:00 the day before under one of the two offsets.
pub fn local_midnight(day: time::Date) -> i64 {
    const DAY_SECONDS: i64 = 24 * 60 * 60;

    let midnight = day.midnight();
    let around = midnight.assume_utc().unix_timestamp();
    let [before, after] = [around - DAY_SECONDS, around + DAY_SECONDS].map(|nearby| {
        midnight
            .assume_offset(local_offset_at(nearby))
            .unix_timestamp()
    });

    let (earliest, latest) = (before.min(after), before.max(after));
    if local_date(earliest) >= day {
        earliest
    } else {
        latest
    }
}
