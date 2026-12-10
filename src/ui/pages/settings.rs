use crate::{
    settings::{Accent, Appearance},
    state::State,
    ui::{components::segmentedcontrol::segmentedcontrol, theme},
};
use rune::{El, ScrollSpec, TextStyle, col, el, row, text};
use rune_kit::{ControlSize, Kit, SegmentedMetrics, Slider, Switch};

fn label(value: impl Into<String>, dark: bool) -> El {
    text(value)
        .font(TextStyle::new(15.0, 450.0))
        .color(theme::text(dark))
}
fn muted(value: impl Into<String>, dark: bool) -> El {
    text(value)
        .font(TextStyle::new(12.0, 400.0))
        .color(theme::muted_text(dark))
}
fn divider(dark: bool) -> El {
    el().w_full().h(1.0).fill(theme::divider(dark))
}
fn setting_row(name: &'static str, control: El, dark: bool) -> El {
    row()
        .w_full()
        .h(58.0)
        .center_y()
        .gap(16.0)
        .child(label(name, dark).grow(1.0))
        .child(control)
}
fn section(name: &'static str, card: El, dark: bool) -> El {
    col()
        .w_full()
        .gap(10.0)
        .child(
            text(name)
                .font(TextStyle::new(15.0, 650.0))
                .color(theme::muted_text(dark))
                .pl(14.0),
        )
        .child(card.radius(18.0).fill(theme::surface(dark)).px(20.0))
}
fn color_options(s: &State, k: &Kit) -> El {
    let mut options = row().gap(9.0).center_y();
    for (name, accent) in [
        ("Blue", Accent::Blue),
        ("Purple", Accent::Purple),
        ("Pink", Accent::Pink),
        ("Orange", Accent::Orange),
        ("Green", Accent::Green),
        ("Gray", Accent::Gray),
    ] {
        let selected = s.settings.accent == accent;
        let mut dot = el()
            .size(
                if selected { 27.0 } else { 23.0 },
                if selected { 27.0 } else { 23.0 },
            )
            .radius(14.0)
            .center()
            .fill(theme::accent_color(accent));
        if selected {
            dot = dot.child(
                text("✓")
                    .font(TextStyle::new(16.0, 700.0))
                    .color(theme::on_accent()),
            );
        }
        let button = el().size(33.0, 33.0).radius(17.0).center().child(dot);
        options = options.child(
            k.interactive(button)
                .key(name)
                .role("button")
                .label(format!("Accent color {name}"))
                .focusable(true)
                .on_press(move |state: &mut State| {
                    state.settings.accent = accent;
                    state.save_settings();
                }),
        );
    }
    options
}
fn duration_row(
    name: &'static str,
    value: u32,
    min: u32,
    max: u32,
    kind: u8,
    dark: bool,
    k: &Kit,
) -> El {
    let mut control = row().center_y().gap(9.0);
    for (symbol, delta) in [("−", -1i32), ("+", 1i32)] {
        let button = el()
            .size(28.0, 28.0)
            .radius(8.0)
            .center()
            .fill(theme::control_surface(dark))
            .child(label(symbol, dark));
        let button = k
            .interactive(button)
            .key(format!("{name}-{symbol}"))
            .role("button")
            .label(format!(
                "{} {name}",
                if delta < 0 { "Decrease" } else { "Increase" }
            ))
            .focusable(true)
            .on_press(move |state: &mut State| {
                let field = match kind {
                    0 => &mut state.settings.focus_minutes,
                    1 => &mut state.settings.short_minutes,
                    2 => &mut state.settings.long_minutes,
                    _ => &mut state.settings.long_interval,
                };
                *field = (*field as i32 + delta).clamp(min as i32, max as i32) as u32;
                if kind == 3 {
                    state.save_settings();
                } else {
                    state.sync_timer_durations();
                }
            });
        if delta > 0 {
            control = control.child(
                label(
                    if kind == 3 {
                        format!("{value} sessions")
                    } else {
                        format!("{value} min")
                    },
                    dark,
                )
                .w(77.0),
            );
        }
        control = control.child(button);
    }
    setting_row(name, control, dark)
}
pub fn view(s: &State, dark: bool) -> El {
    let k = theme::kit(dark, &s.settings);
    let selected = Some(match s.settings.appearance {
        Appearance::Auto => 0,
        Appearance::Light => 1,
        Appearance::Dark => 2,
    });
    let theme_control = segmentedcontrol(
        dark,
        &["Auto", "Light", "Dark"],
        selected,
        245.0,
        Some(SegmentedMetrics {
            inset: 3.0,
            gap: 3.0,
            height: 40.0,
            radius: 14.0,
            ..SegmentedMetrics::kit(&k)
        }),
        &s.settings,
        |state: &mut State, i, _| {
            state.settings.appearance = match i {
                1 => Appearance::Light,
                2 => Appearance::Dark,
                _ => Appearance::Auto,
            };
            state.save_settings();
        },
    );
    let appearance = section(
        "Appearance",
        col()
            .w_full()
            .child(setting_row("Theme", theme_control, dark))
            .child(divider(dark))
            .child(setting_row("Accent color", color_options(s, &k), dark)),
        dark,
    );
    let timer = section(
        "Timer",
        col()
            .w_full()
            .child(duration_row(
                "Default focus duration",
                s.settings.focus_minutes,
                1,
                180,
                0,
                dark,
                &k,
            ))
            .child(divider(dark))
            .child(duration_row(
                "Short break duration",
                s.settings.short_minutes,
                1,
                60,
                1,
                dark,
                &k,
            ))
            .child(divider(dark))
            .child(duration_row(
                "Long break duration",
                s.settings.long_minutes,
                1,
                120,
                2,
                dark,
                &k,
            ))
            .child(divider(dark))
            .child(duration_row(
                "Long break interval",
                s.settings.long_interval,
                2,
                12,
                3,
                dark,
                &k,
            )),
        dark,
    );
    let speed = format!("{:.2}×", s.settings.animation_speed);
    let slider = Slider::new("animation-speed", s.settings.animation_speed)
        .range(0.5..=2.0)
        .step(0.05)
        .width(180.0)
        .label("Animation speed")
        .hide_label()
        .value_text(speed.clone())
        .on_change(|state: &mut State, value, _| {
            state.settings.animation_speed = value;
            state.save_settings();
        })
        .build(&k);
    let reduce = Switch::new(s.settings.reduce_motion)
        .label("Reduce motion")
        .hide_label()
        .control_size(ControlSize::Regular)
        .flat()
        .on_toggle(|state: &mut State| {
            state.settings.reduce_motion = !state.settings.reduce_motion;
            state.save_settings();
        })
        .build(&k)
        .key("reduce-motion");
    let motion = section(
        "Motion",
        col()
            .w_full()
            .child(setting_row(
                "Animation speed",
                row()
                    .center_y()
                    .gap(14.0)
                    .child(slider)
                    .child(muted(speed, dark)),
                dark,
            ))
            .child(divider(dark))
            .child(setting_row("Reduce motion", reduce, dark)),
        dark,
    );
    let general = section(
        "General",
        col().w_full().py(16.0).child(muted(
            "Launch at login, system tray and sounds are unavailable in this build.",
            dark,
        )),
        dark,
    );
    col()
        .key("settings-page")
        .w_full()
        .h_full()
        .min_h(0.0)
        .fill(theme::background(dark))
        .child(
            row().w_full().h(62.0).center().child(
                text("Settings")
                    .font(TextStyle::new(22.0, 700.0))
                    .color(theme::text(dark)),
            ),
        )
        .child(
            col()
                .key("settings-scroll")
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .scroll(ScrollSpec::default())
                .child(
                    row().w_full().center().child(
                        col()
                            .w_full()
                            .max_w(760.0)
                            .px(26.0)
                            .pb(32.0)
                            .gap(25.0)
                            .child(appearance)
                            .child(general)
                            .child(timer)
                            .child(motion),
                    ),
                ),
        )
}
