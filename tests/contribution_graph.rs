//! Calendar positions and intensity are independent of Rune rendering.

use chrono::{Datelike, NaiveDate, Weekday};
use focustime::{
    database::overview::ContributionDay,
    ui::components::contribution_graph::{Calendar, intensity},
};

fn date(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).unwrap()
}

#[test]
fn empty_calendar_fills_real_dates_and_preserves_monday_first_alignment() {
    let calendar = Calendar::new(2025, &[]);
    assert_eq!(calendar.weeks.len(), 53);
    assert_eq!(calendar.weeks[0][0], None);
    let (column, weekday, first) = calendar.day(date(2025, 1, 1)).unwrap();
    assert_eq!((column, weekday, first.level), (0, 2, 0));
    assert_eq!(calendar.day(date(2025, 12, 31)).unwrap().1, 2);
    assert_eq!(calendar.weeks.iter().flatten().flatten().count(), 365);
    assert!(
        calendar
            .weeks
            .iter()
            .flatten()
            .flatten()
            .all(|day| day.seconds == 0)
    );
}

#[test]
fn leap_day_month_boundaries_and_year_edges_keep_their_weekday_rows() {
    let calendar = Calendar::new(2024, &[]);
    assert_eq!(calendar.weeks.iter().flatten().flatten().count(), 366);
    assert_eq!(calendar.day(date(2024, 1, 1)).unwrap().1, 0);
    assert_eq!(calendar.day(date(2024, 2, 29)).unwrap().1, 3);
    assert_eq!(calendar.day(date(2024, 3, 1)).unwrap().1, 4);
    assert_eq!(calendar.day(date(2024, 12, 31)).unwrap().1, 1);
    assert!(calendar.day(date(2023, 12, 31)).is_none());
    assert!(calendar.day(date(2025, 1, 1)).is_none());
    for &(month, column) in &calendar.months {
        assert_eq!(calendar.day(date(2024, month, 1)).unwrap().0, column);
    }
    assert_eq!(date(2024, 2, 29).weekday(), Weekday::Thu);
    let sunday_start = Calendar::new(2023, &[]);
    assert_eq!(sunday_start.day(date(2023, 1, 1)).unwrap().1, 6);
    assert_eq!(sunday_start.day(date(2023, 12, 31)).unwrap().1, 6);
}

#[test]
fn recorded_days_fill_multiple_cells_at_all_five_intensities() {
    let dates = [1, 2, 3, 4, 5];
    let seconds = [0, 1, 1800, 3600, 7200];
    let recorded: Vec<_> = dates
        .into_iter()
        .zip(seconds)
        .map(|(day, seconds)| ContributionDay {
            date: date(2026, 1, day),
            seconds,
            completed_sessions: u64::from(day > 1),
        })
        .collect();
    let calendar = Calendar::new(2026, &recorded);
    for (index, day) in dates.into_iter().enumerate() {
        let cell = calendar.day(date(2026, 1, day)).unwrap().2;
        assert_eq!(cell.seconds, seconds[index]);
        assert_eq!(cell.level, index);
    }
    assert_eq!(intensity(1799), 1);
    assert_eq!(intensity(3599), 2);
    assert_eq!(intensity(7199), 3);
    assert_eq!(intensity(7200), 4);
}
