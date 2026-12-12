//! Seven-day Overview from the SQLite read model.

use crate::{
    database::overview::Overview,
    localization as l10n,
    state::State,
    ui::{
        components::{
            contribution_graph::{Calendar, contribution_graph},
            data_layout::{content_card, metric_card},
            page_surface::page_surface,
        },
        theme,
    },
    utils::time,
};
use chrono::{Datelike, Weekday};
use rune::{El, ScrollSpec, TextStyle, col, el, row, text};

fn weekday_key(day: Weekday) -> &'static str {
    match day {
        Weekday::Mon => "weekday-mon",
        Weekday::Tue => "weekday-tue",
        Weekday::Wed => "weekday-wed",
        Weekday::Thu => "weekday-thu",
        Weekday::Fri => "weekday-fri",
        Weekday::Sat => "weekday-sat",
        Weekday::Sun => "weekday-sun",
    }
}

fn metrics(s: &State, data: &Overview, dark: bool, compact: bool) -> El {
    let locale = s.settings.locale;
    let cards = [
        metric_card(
            l10n::text(locale, "overview-total-focus"),
            l10n::format_duration(locale, data.total_focus_seconds),
            dark,
        ),
        metric_card(
            l10n::text(locale, "overview-completed"),
            data.completed_focus_sessions.to_string(),
            dark,
        ),
        metric_card(
            l10n::text(locale, "overview-average"),
            l10n::format_duration(locale, data.average_completed_focus_seconds),
            dark,
        ),
    ];
    if compact {
        let mut layout = col().w_full().gap(10.0);
        for card in cards {
            layout = layout.child(card);
        }
        layout
    } else {
        let mut layout = row().w_full().gap(12.0);
        for card in cards {
            layout = layout.child(card);
        }
        layout
    }
}

fn daily_chart(s: &State, data: &Overview, dark: bool) -> El {
    let max = data
        .daily
        .iter()
        .map(|day| day.seconds)
        .max()
        .unwrap_or(0)
        .max(1);
    let mut bars = row().w_full().h(150.0).gap(8.0).items_end();
    for day in &data.daily {
        let height = if day.seconds == 0 {
            0.0
        } else {
            (day.seconds as f32 / max as f32 * 88.0).max(4.0)
        };
        let bar = el()
            .w_full()
            .h(height)
            .radius(5.0)
            .fill(theme::accent_color(s.settings.accent));
        bars = bars.child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .h(150.0)
                .gap(5.0)
                .items_center()
                .justify_end()
                .child(
                    text(time::format_time(day.seconds))
                        .font(TextStyle::new(10.0, 450.0))
                        .color(theme::muted_text(dark))
                        .truncate(),
                )
                .child(col().w_full().h(95.0).justify_end().child(bar))
                .child(
                    text(l10n::text(
                        s.settings.locale,
                        weekday_key(day.date.weekday()),
                    ))
                    .font(TextStyle::new(11.0, 500.0))
                    .color(theme::muted_text(dark))
                    .truncate(),
                ),
        );
    }
    content_card(
        col()
            .w_full()
            .gap(12.0)
            .child(
                text(l10n::text(s.settings.locale, "overview-daily"))
                    .font(TextStyle::new(15.0, 650.0))
                    .color(theme::text(dark)),
            )
            .child(bars),
        dark,
    )
}

fn distribution(s: &State, data: &Overview, dark: bool) -> El {
    let entries = [
        (
            "timer-mode-focus",
            data.distribution.pomodoro,
            theme::accent_color(s.settings.accent),
        ),
        (
            "timer-mode-short-break",
            data.distribution.short_break,
            theme::active_surface(dark),
        ),
        (
            "timer-mode-long-break",
            data.distribution.long_break,
            theme::muted_text(dark),
        ),
    ];
    let total = entries
        .iter()
        .map(|(_, duration, _)| duration)
        .sum::<u64>()
        .max(1);
    let mut content = col().w_full().gap(14.0).child(
        text(l10n::text(s.settings.locale, "overview-distribution"))
            .font(TextStyle::new(15.0, 650.0))
            .color(theme::text(dark)),
    );
    for (label, seconds, color) in entries {
        let share = seconds as f32 / total as f32;
        content = content.child(
            col()
                .w_full()
                .gap(7.0)
                .child(
                    row()
                        .w_full()
                        .justify_between()
                        .child(
                            text(l10n::text(s.settings.locale, label))
                                .font(TextStyle::new(13.0, 500.0))
                                .color(theme::text(dark)),
                        )
                        .child(
                            text(l10n::format_duration(s.settings.locale, seconds))
                                .font(TextStyle::new(12.0, 400.0))
                                .color(theme::muted_text(dark)),
                        ),
                )
                .child(
                    row()
                        .w_full()
                        .h(7.0)
                        .radius(4.0)
                        .fill(theme::background(dark))
                        .child(el().grow(share).min_w(0.0).h(7.0).radius(4.0).fill(color))
                        .child(el().grow(1.0 - share).min_w(0.0).h(7.0)),
                ),
        );
    }
    content_card(content, dark)
}

/// Renders the current seven-day Overview, including zero-activity days.
pub fn view(s: &State, dark: bool, compact: bool) -> El {
    let locale = s.settings.locale;
    let mut content = col()
        .w_full()
        .max_w(860.0)
        .px(24.0)
        .pt(25.0)
        .pb(32.0)
        .gap(18.0);
    if let Some(data) = &s.overview {
        content = content.child(metrics(s, data, dark, compact));
        if data.total_focus_seconds == 0
            && data.distribution.short_break == 0
            && data.distribution.long_break == 0
        {
            content = content.child(content_card(
                text(l10n::text(locale, "overview-no-activity"))
                    .font(TextStyle::new(13.0, 400.0))
                    .color(theme::muted_text(dark)),
                dark,
            ));
        }
        content = content
            .child(daily_chart(s, data, dark))
            .child(contribution_graph(
                &Calendar::new(data.year, &data.contributions),
                locale,
                dark,
                s.settings.accent,
            ))
            .child(distribution(s, data, dark));
    } else {
        let key = if s.database_error.is_some() {
            "data-unavailable"
        } else {
            "data-loading"
        };
        content = content.child(content_card(
            text(l10n::text(locale, key))
                .font(TextStyle::new(13.0, 400.0))
                .color(theme::muted_text(dark)),
            dark,
        ));
    }
    page_surface("overview-page", dark).child(
        col()
            .key("overview-scroll")
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .scroll(ScrollSpec::default())
            .child(row().w_full().center().child(content)),
    )
}
