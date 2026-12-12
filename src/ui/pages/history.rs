//! Filtered, paginated, date-grouped session history.

use crate::{
    database::{
        Session, SessionMode, SessionStatus,
        date::{DateRange, local_datetime},
    },
    localization as l10n,
    state::State,
    ui::{
        components::{
            data_layout::{content_card, metric_card},
            page_surface::page_surface,
            select::{SelectProps, select},
        },
        theme,
    },
    utils::time,
};
use rune::{El, ScrollSpec, TextStyle, col, el, row, text};
use rune_kit::{SelectOption, root};

fn session_entry(session: &Session, s: &State, dark: bool) -> El {
    let locale = s.settings.locale;
    let mode_key = match session.mode {
        SessionMode::Pomodoro => "timer-mode-focus",
        SessionMode::ShortBreak => "timer-mode-short-break",
        SessionMode::LongBreak => "timer-mode-long-break",
    };
    let status_key = match session.status {
        SessionStatus::Completed => "history-completed-status",
        SessionStatus::Interrupted => "history-interrupted-status",
    };
    let status_color =
        if session.status == SessionStatus::Completed && session.mode == SessionMode::Pomodoro {
            theme::accent_color(s.settings.accent)
        } else {
            theme::muted_text(dark)
        };
    let first = local_datetime(session.started_at)
        .map(|value| value.format("%H:%M").to_string())
        .unwrap_or_else(|| "—".to_owned());
    let last = local_datetime(session.ended_at)
        .map(|value| value.format("%H:%M").to_string())
        .unwrap_or_else(|| "—".to_owned());
    let time_span = format!("{first}–{last}");
    let detail = format!(
        "{} {}  ·  {} {}",
        l10n::text(locale, "history-active"),
        time::format_time(session.active_seconds as u64),
        l10n::text(locale, "history-planned"),
        time::format_time(session.planned_seconds as u64)
    );
    content_card(
        col()
            .w_full()
            .gap(7.0)
            .child(
                row()
                    .w_full()
                    .gap(12.0)
                    .center_y()
                    .child(
                        text(l10n::text(locale, mode_key))
                            .font(TextStyle::new(14.0, 650.0))
                            .color(theme::text(dark))
                            .grow(1.0),
                    )
                    .child(
                        text(l10n::text(locale, status_key))
                            .font(TextStyle::new(11.0, 600.0))
                            .color(status_color),
                    ),
            )
            .child(
                row()
                    .w_full()
                    .gap(12.0)
                    .center_y()
                    .child(
                        text(time_span)
                            .font(TextStyle::new(12.0, 400.0))
                            .color(theme::muted_text(dark))
                            .grow(1.0),
                    )
                    .child(
                        text(detail)
                            .font(TextStyle::new(11.0, 400.0))
                            .color(theme::muted_text(dark))
                            .truncate(),
                    ),
            ),
        dark,
    )
    .key(format!("history-session-{}", session.id))
}

fn session_list(s: &State, dark: bool) -> El {
    let locale = s.settings.locale;
    let Some(page) = &s.history_page else {
        let key = if s.database_error.is_some() {
            "data-unavailable"
        } else {
            "data-loading"
        };
        return content_card(
            text(l10n::text(locale, key))
                .font(TextStyle::new(13.0, 400.0))
                .color(theme::muted_text(dark)),
            dark,
        );
    };
    if page.sessions.is_empty() {
        return content_card(
            text(l10n::text(locale, "history-empty"))
                .font(TextStyle::new(13.0, 400.0))
                .color(theme::muted_text(dark)),
            dark,
        );
    }
    let mut list = col().w_full().gap(10.0);
    let mut last_date = None;
    for session in &page.sessions {
        let date = local_datetime(session.started_at).map(|value| value.date_naive());
        if date != last_date {
            last_date = date;
            let title = date
                .map(|value| value.format("%d/%m/%Y").to_string())
                .unwrap_or_else(|| "—".to_owned());
            list = list.child(
                text(title)
                    .font(TextStyle::new(13.0, 650.0))
                    .color(theme::muted_text(dark))
                    .pt(8.0),
            );
        }
        list = list.child(session_entry(session, s, dark));
    }
    if page.has_more {
        let label = l10n::text(locale, "history-load-more");
        let button = el()
            .h(36.0)
            .px(16.0)
            .center()
            .radius(10.0)
            .fill(theme::active_surface(dark))
            .child(
                text(label.clone())
                    .font(TextStyle::new(12.0, 600.0))
                    .color(theme::text(dark)),
            );
        list = list.child(
            row().w_full().center().pt(10.0).child(
                theme::kit(dark, &s.settings)
                    .interactive(button)
                    .key("history-load-more")
                    .role("button")
                    .label(label)
                    .focusable(true)
                    .on_press(|state: &mut State| state.load_more_history()),
            ),
        );
    }
    list
}

/// Renders localized History with local-date filters and incremental session loading.
pub fn view(s: &State, dark: bool, compact: bool) -> El {
    let locale = s.settings.locale;
    let mut layer = Vec::new();
    let filter = select(
        SelectProps {
            key: "history-range",
            label: l10n::text(locale, "history-range-label"),
            options: [
                DateRange::Today,
                DateRange::ThisWeek,
                DateRange::ThisMonth,
                DateRange::AllTime,
            ]
            .into_iter()
            .map(|range| SelectOption::new(range.code(), l10n::text(locale, range.label_key())))
            .collect(),
            current: s.history_range.code(),
            open: s.history_filter_open,
            disabled: false,
        },
        dark,
        &s.settings,
        &mut layer,
        |state: &mut State| state.history_filter_open = !state.history_filter_open,
        |state: &mut State| state.history_filter_open = false,
        |state: &mut State, value, _| {
            state.history_filter_open = false;
            state.set_history_range(DateRange::from_code(value));
        },
    );
    let header = if compact {
        row().w_full().child(filter)
    } else {
        row().w_full().justify_end().child(filter)
    };
    let mut content = col()
        .w_full()
        .max_w(860.0)
        .px(24.0)
        .pt(25.0)
        .pb(32.0)
        .gap(18.0)
        .child(header);
    if let Some(page) = &s.history_page {
        let cards = [
            metric_card(
                l10n::text(locale, "history-total-tracked"),
                l10n::format_duration(locale, page.total_tracked_seconds),
                dark,
            ),
            metric_card(
                l10n::text(locale, "history-completed"),
                page.completed_focus_sessions.to_string(),
                dark,
            ),
        ];
        let mut metrics = if compact {
            col().w_full().gap(10.0)
        } else {
            row().w_full().gap(12.0)
        };
        for card in cards {
            metrics = metrics.child(card);
        }
        content = content.child(metrics);
    }
    content = content.child(session_list(s, dark));
    let body = page_surface("history-page", dark).child(
        col()
            .key("history-scroll")
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .scroll(ScrollSpec::default())
            .child(row().w_full().center().child(content)),
    );
    root(body, layer)
}
