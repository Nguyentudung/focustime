//! Responsive navigation sidebar and page-selection controls.

use crate::localization as l10n;
use crate::state::{Page, State};
use crate::ui::theme;
use rune::{El, Icon, TextStyle, col, icon, row, text};
use rune_kit::{ControlSize, IconButton, IconButtonMetrics, IconButtonVariant, Kit};

static DASHBOARD: Icon = Icon::svg(
    "dashboard",
    include_str!("../../assets/icons/home-2-outlined-rounded.svg"),
);
static DASHBOARD_ACTIVE: Icon = Icon::svg(
    "dashboard-active",
    include_str!("../../assets/icons/home-2-solid-rounded.svg"),
);
static TIMER: Icon = Icon::svg(
    "timer",
    include_str!("../../assets/icons/alarm-1-outlined-rounded.svg"),
);
static TIMER_ACTIVE: Icon = Icon::svg(
    "timer-active",
    include_str!("../../assets/icons/alarm-1-solid-rounded.svg"),
);
static HISTORY: Icon = Icon::svg(
    "history",
    include_str!("../../assets/icons/calendar-days-outlined-rounded.svg"),
);
static HISTORY_ACTIVE: Icon = Icon::svg(
    "history-active",
    include_str!("../../assets/icons/calendar-days-solid-rounded.svg"),
);
static SETTINGS: Icon = Icon::svg(
    "settings",
    include_str!("../../assets/icons/gear-1-outlined-rounded.svg"),
);
static SETTINGS_ACTIVE: Icon = Icon::svg(
    "settings-active",
    include_str!("../../assets/icons/gear-1-solid-rounded.svg"),
);
static PANEL: Icon = Icon::svg(
    "panel",
    include_str!("../../assets/icons/panel-left-stroke-rounded.svg"),
);

const EXPANDED_WIDTH: f32 = 216.0;
const COLLAPSED_WIDTH: f32 = 64.0;
const NAV_ICON_SIZE: f32 = 20.0;
const NAV_ROW_HEIGHT: f32 = 44.0;

struct NavContext<'a> {
    state: &'a State,
    kit: &'a Kit,
    dark: bool,
    expanded: bool,
}

fn item(
    page: Page,
    key: &'static str,
    message: &'static str,
    outlined: &'static Icon,
    solid: &'static Icon,
    ctx: &NavContext<'_>,
) -> El {
    let label = l10n::text(ctx.state.settings.locale, message);
    let active = ctx.state.navigation.page == page;
    let ink = theme::text(ctx.dark);
    let glyph = if active { solid } else { outlined };
    let mut content = row()
        .w_full()
        .h(NAV_ROW_HEIGHT)
        .center_y()
        .radius(12.0)
        .fill(if active {
            theme::active_surface(ctx.dark)
        } else {
            theme::surface(ctx.dark)
        })
        .child(
            icon(glyph, NAV_ICON_SIZE)
                .icon_one_color()
                .color(ink)
                .a11y_hidden(),
        );
    if ctx.expanded {
        content = content.pl(14.0).gap(12.0).child(
            text(label.clone())
                .font(TextStyle::new(15.0, if active { 650.0 } else { 400.0 }))
                .color(ink)
                .a11y_hidden(),
        );
    } else {
        content = content.center();
    }
    ctx.kit
        .interactive(content)
        .key(key)
        .role("button")
        .label(label.clone())
        .help(label)
        .focusable(true)
        .on_press(move |state: &mut State| state.navigation.select(page))
}

/// Renders navigation and uses the compact icon-only layout when requested.
pub fn view(s: &State, dark: bool, compact: bool) -> El {
    let mut k = theme::kit(dark, &s.settings);
    let mut icon_metrics = IconButtonMetrics::kit(&k);
    icon_metrics.regular = IconButtonMetrics {
        size: NAV_ROW_HEIGHT,
        radius: 12.0,
        icon: NAV_ICON_SIZE,
    };
    k.metrics.icon_button = Some(icon_metrics);
    let expanded = s.navigation.expanded && !compact;
    let ctx = NavContext {
        state: s,
        kit: &k,
        dark,
        expanded,
    };
    let width = if expanded {
        EXPANDED_WIDTH
    } else {
        COLLAPSED_WIDTH
    };
    let toggle_label = l10n::text(
        s.settings.locale,
        if expanded {
            "nav-collapse-sidebar"
        } else {
            "nav-expand-sidebar"
        },
    );
    let toggle = IconButton::new(&PANEL)
        .variant(IconButtonVariant::GhostMuted)
        .control_size(ControlSize::Regular)
        .label(toggle_label.clone())
        .help(toggle_label)
        .on_press(|state: &mut State| state.navigation.toggle())
        .build(&k)
        .key("sidebar-toggle");
    let header = if compact {
        row().w_full().h(56.0)
    } else if expanded {
        row()
            .w_full()
            .h(56.0)
            .center_y()
            .child(
                text("FocusTime")
                    .key("sidebar-title")
                    .font(TextStyle::new(18.0, 700.0))
                    .color(theme::text(dark))
                    .grow(1.0),
            )
            .child(toggle)
    } else {
        row().w_full().h(56.0).center().child(toggle)
    };
    col()
        .key("app-sidebar")
        .w(width)
        .h_full()
        .min_h(0.0)
        .fill(theme::surface(dark))
        .px(8.0)
        .pt(8.0)
        .gap(8.0)
        .child(header)
        .child(item(
            Page::Dashboard,
            "Dashboard",
            "nav-dashboard",
            &DASHBOARD,
            &DASHBOARD_ACTIVE,
            &ctx,
        ))
        .child(item(
            Page::Timer,
            "Timer",
            "nav-timer",
            &TIMER,
            &TIMER_ACTIVE,
            &ctx,
        ))
        .child(item(
            Page::History,
            "History",
            "nav-history",
            &HISTORY,
            &HISTORY_ACTIVE,
            &ctx,
        ))
        .child(item(
            Page::Settings,
            "Settings",
            "nav-settings",
            &SETTINGS,
            &SETTINGS_ACTIVE,
            &ctx,
        ))
}
