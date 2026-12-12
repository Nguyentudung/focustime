//! Current-year focus calendar and its theme-aware Rune rendering.

use crate::{
    database::overview::ContributionDay,
    localization as l10n,
    settings::{Accent, Locale},
    ui::{components::data_layout::content_card, theme},
};
use chrono::{Datelike, Duration, NaiveDate};
use fluent_bundle::FluentArgs;
use rune::{Color, El, TextStyle, col, el, row, text};
use std::collections::HashMap;

const CELL: f32 = 11.0;
const GAP: f32 = 3.0;
const STEP: f32 = CELL + GAP;

/// Minimum active seconds for each nonzero level: any, 30m, 1h, and 2h.
pub const INTENSITY_THRESHOLDS: [u64; 4] = [1, 1800, 3600, 7200];

/// Returns a level from 0 (none) to 4 (at least two hours).
pub fn intensity(seconds: u64) -> usize {
    INTENSITY_THRESHOLDS
        .iter()
        .filter(|&&threshold| seconds >= threshold)
        .count()
}

/// One date in a Monday-first contribution calendar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CalendarDay {
    /// Local date.
    pub date: NaiveDate,
    /// Recorded active Pomodoro seconds.
    pub seconds: u64,
    /// Completed Pomodoro count.
    pub completed_sessions: u64,
    /// Theme-independent intensity from zero to four.
    pub level: usize,
}

/// A full calendar year aligned into Monday-to-Sunday columns.
#[derive(Clone, Debug)]
pub struct Calendar {
    /// Displayed year.
    pub year: i32,
    /// Each week has seven rows; dates outside the year are absent.
    pub weeks: Vec<[Option<CalendarDay>; 7]>,
    /// Month number and the week column containing its first date.
    pub months: Vec<(u32, usize)>,
}

impl Calendar {
    /// Fills missing local dates with zero activity without creating database rows.
    pub fn new(year: i32, recorded: &[ContributionDay]) -> Self {
        let first = NaiveDate::from_ymd_opt(year, 1, 1).expect("valid calendar year");
        let last = NaiveDate::from_ymd_opt(year, 12, 31).expect("valid calendar year");
        let start = first - Duration::days(first.weekday().num_days_from_monday() as i64);
        let final_sunday = last + Duration::days(6 - last.weekday().num_days_from_monday() as i64);
        let count = (final_sunday - start).num_days() / 7 + 1;
        let by_date: HashMap<_, _> = recorded.iter().map(|day| (day.date, day)).collect();
        let mut weeks = Vec::with_capacity(count as usize);
        for week in 0..count {
            weeks.push(std::array::from_fn(|weekday| {
                let date = start + Duration::days(week * 7 + weekday as i64);
                if date.year() != year {
                    return None;
                }
                let recorded = by_date.get(&date);
                let seconds = recorded.map_or(0, |day| day.seconds);
                Some(CalendarDay {
                    date,
                    seconds,
                    completed_sessions: recorded.map_or(0, |day| day.completed_sessions),
                    level: intensity(seconds),
                })
            }));
        }
        let months = (1..=12)
            .map(|month| {
                let date = NaiveDate::from_ymd_opt(year, month, 1).expect("valid month");
                (month, ((date - start).num_days() / 7) as usize)
            })
            .collect();
        Self {
            year,
            weeks,
            months,
        }
    }

    /// Finds a local date in its Monday-first week column.
    pub fn day(&self, date: NaiveDate) -> Option<(usize, usize, &CalendarDay)> {
        self.weeks.iter().enumerate().find_map(|(column, week)| {
            week.iter().enumerate().find_map(|(weekday, cell)| {
                cell.as_ref()
                    .filter(|cell| cell.date == date)
                    .map(|cell| (column, weekday, cell))
            })
        })
    }
}

fn palette(dark: bool, accent: Accent, level: usize) -> Color {
    if level == 0 {
        theme::control_surface(dark)
    } else {
        let fraction = [0.0, 0.28, 0.48, 0.72, 1.0][level.min(4)];
        theme::surface(dark).mix(theme::accent_color(accent), fraction)
    }
}

fn month_key(month: u32, full: bool) -> &'static str {
    const SHORT: [&str; 12] = [
        "month-jan",
        "month-feb",
        "month-mar",
        "month-apr",
        "month-may",
        "month-jun",
        "month-jul",
        "month-aug",
        "month-sep",
        "month-oct",
        "month-nov",
        "month-dec",
    ];
    const FULL: [&str; 12] = [
        "month-january",
        "month-february",
        "month-march",
        "month-april",
        "month-may-full",
        "month-june",
        "month-july",
        "month-august",
        "month-september",
        "month-october",
        "month-november",
        "month-december",
    ];
    if full {
        FULL[(month - 1) as usize]
    } else {
        SHORT[(month - 1) as usize]
    }
}

fn date_label(locale: Locale, date: NaiveDate) -> String {
    let mut args = FluentArgs::new();
    args.set("month", l10n::text(locale, month_key(date.month(), true)));
    args.set("day", date.day() as i64);
    args.set("year", date.year() as i64);
    l10n::text_with(locale, "contribution-date", Some(&args))
}

fn square(day: &CalendarDay, locale: Locale, dark: bool, accent: Accent) -> El {
    el().key(format!("contribution-{}", day.date))
        .w(CELL)
        .h(CELL)
        .radius(2.5)
        .fill(palette(dark, accent, day.level))
        .help(date_label(locale, day.date))
        .help_row(l10n::format_duration(locale, day.seconds))
        .help_row(l10n::format_count(
            locale,
            "contribution-completed-count",
            u32::try_from(day.completed_sessions).unwrap_or(u32::MAX),
        ))
        .help_delay(0.2)
}

/// Renders a reusable, horizontally scrollable contribution calendar card.
pub fn contribution_graph(calendar: &Calendar, locale: Locale, dark: bool, accent: Accent) -> El {
    let mut month_row = row().h(18.0);
    for (index, &(month, column)) in calendar.months.iter().enumerate() {
        let next = calendar
            .months
            .get(index + 1)
            .map_or(calendar.weeks.len(), |item| item.1);
        let span = (next - column) as f32 * STEP;
        month_row = month_row.child(
            text(l10n::text(locale, month_key(month, false)))
                .w(span)
                .font(TextStyle::new(10.0, 500.0))
                .color(theme::muted_text(dark))
                .truncate(),
        );
    }
    let mut week_row = row().gap(GAP);
    for week in &calendar.weeks {
        let mut column = col().w(CELL).gap(GAP);
        for day in week {
            column = column.child(match day {
                Some(day) => square(day, locale, dark, accent),
                None => el().w(CELL).h(CELL),
            });
        }
        week_row = week_row.child(column);
    }
    let mut weekday_labels = col().w(26.0).gap(GAP).child(el().h(18.0));
    for key in [
        "weekday-mon",
        "weekday-tue",
        "weekday-wed",
        "weekday-thu",
        "weekday-fri",
        "weekday-sat",
        "weekday-sun",
    ] {
        weekday_labels = weekday_labels.child(
            text(l10n::text(locale, key))
                .h(CELL)
                .font(TextStyle::new(10.0, 450.0))
                .color(theme::muted_text(dark))
                .truncate(),
        );
    }
    let grid_width = calendar.weeks.len() as f32 * STEP;
    let grid = col()
        .w(grid_width)
        .gap(3.0)
        .child(month_row)
        .child(week_row);
    let mut legend = row().gap(5.0).center_y().child(
        text(l10n::text(locale, "contribution-less"))
            .font(TextStyle::new(10.0, 450.0))
            .color(theme::muted_text(dark)),
    );
    for level in 0..=4 {
        legend = legend.child(
            el().w(CELL)
                .h(CELL)
                .radius(2.5)
                .fill(palette(dark, accent, level)),
        );
    }
    legend = legend.child(
        text(l10n::text(locale, "contribution-more"))
            .font(TextStyle::new(10.0, 450.0))
            .color(theme::muted_text(dark)),
    );
    content_card(
        col()
            .w_full()
            .gap(14.0)
            .child(
                row()
                    .w_full()
                    .justify_between()
                    .child(
                        text(l10n::text(locale, "contribution-title"))
                            .font(TextStyle::new(15.0, 650.0))
                            .color(theme::text(dark)),
                    )
                    .child(
                        text(calendar.year.to_string())
                            .font(TextStyle::new(12.0, 500.0))
                            .color(theme::muted_text(dark)),
                    ),
            )
            .child(
                row().w_full().gap(8.0).child(weekday_labels).child(
                    el().key("contribution-scroll")
                        .grow(1.0)
                        .min_w(0.0)
                        .scroll_x()
                        .child(grid),
                ),
            )
            .child(row().w_full().justify_end().child(legend)),
        dark,
    )
}
