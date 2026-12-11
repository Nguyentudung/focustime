use crate::{
    font, localization as l10n,
    settings::{Accent, Appearance, Locale},
    state::State,
    ui::{
        components::{
            segmentedcontrol::segmentedcontrol,
            select::{SelectProps, select},
        },
        theme,
    },
};
use fluent_bundle::FluentArgs;
use rune::{El, ScrollSpec, TextStyle, col, el, row, text};
use rune_kit::{ControlSize, Kit, SegmentedMetrics, SelectOption, Slider, Switch, root};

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
fn setting_row(name: String, control: El, dark: bool) -> El {
    row()
        .w_full()
        .h(58.0)
        .center_y()
        .gap(16.0)
        .child(label(name, dark).grow(1.0))
        .child(control)
}
fn section(name: String, card: El, dark: bool) -> El {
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
    let locale = s.settings.locale;
    for (key, message, accent) in [
        ("Blue", "accent-blue", Accent::Blue),
        ("Purple", "accent-purple", Accent::Purple),
        ("Pink", "accent-pink", Accent::Pink),
        ("Orange", "accent-orange", Accent::Orange),
        ("Green", "accent-green", Accent::Green),
        ("Gray", "accent-gray", Accent::Gray),
    ] {
        let mut args = FluentArgs::new();
        args.set("color", l10n::text(locale, message));
        let accessibility_label = l10n::text_with(locale, "settings-accent-option", Some(&args));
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
                .key(key)
                .role("button")
                .label(accessibility_label)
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
    id: &'static str,
    name: String,
    value: u32,
    min: u32,
    max: u32,
    kind: u8,
    locale: Locale,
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
            .key(format!("{id}-{symbol}"))
            .role("button")
            .label({
                let mut args = FluentArgs::new();
                args.set(
                    "action",
                    l10n::text(
                        locale,
                        if delta < 0 {
                            "action-decrease"
                        } else {
                            "action-increase"
                        },
                    ),
                );
                args.set("setting", name.clone());
                l10n::text_with(locale, "settings-adjust-value", Some(&args))
            })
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
                    l10n::format_count(
                        locale,
                        if kind == 3 {
                            "sessions-count"
                        } else {
                            "minutes-count"
                        },
                        value,
                    ),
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
    let locale = s.settings.locale;
    let k = theme::kit(dark, &s.settings);
    let mut layer = Vec::new();
    let font_options = std::iter::once(SelectOption::new(
        "",
        l10n::text(locale, "settings-font-system-default"),
    ))
    .chain(
        s.font_families
            .iter()
            .map(|family| SelectOption::new(family.clone(), family.clone())),
    )
    .collect::<Vec<_>>();
    let font_select = select(
        SelectProps {
            key: "font-family",
            label: l10n::text(locale, "settings-font-family"),
            options: font_options,
            current: s.settings.font_family.as_deref().unwrap_or(""),
            open: s.font_select_open,
            disabled: false,
        },
        dark,
        &s.settings,
        &mut layer,
        |state: &mut State| {
            state.language_select_open = false;
            state.font_select_open = !state.font_select_open;
        },
        |state: &mut State| state.font_select_open = false,
        |state: &mut State, family, tx| {
            state.font_select_open = false;
            state.settings.font_family = (!family.is_empty()).then(|| family.to_owned());
            tx.set_font_families(
                font::sans_stack(state.settings.font_family.as_deref()),
                font::DEFAULT_MONO,
            );
            state.font_applied = true;
            state.save_settings();
        },
    );
    let language_select = select(
        SelectProps {
            key: "language",
            label: l10n::text(locale, "settings-language"),
            options: Locale::SUPPORTED
                .iter()
                .map(|language| {
                    SelectOption::new(language.code(), l10n::text(locale, language.label_key()))
                })
                .collect(),
            current: locale.code(),
            open: s.language_select_open,
            disabled: false,
        },
        dark,
        &s.settings,
        &mut layer,
        |state: &mut State| {
            state.font_select_open = false;
            state.language_select_open = !state.language_select_open;
        },
        |state: &mut State| state.language_select_open = false,
        |state: &mut State, code, _| {
            state.language_select_open = false;
            state.settings.locale = Locale::from_code(code);
            state.save_settings();
        },
    );
    let selected = Some(match s.settings.appearance {
        Appearance::Auto => 0,
        Appearance::Light => 1,
        Appearance::Dark => 2,
    });
    let theme_labels = [
        l10n::text(locale, "settings-theme-auto"),
        l10n::text(locale, "settings-theme-light"),
        l10n::text(locale, "settings-theme-dark"),
    ];
    let theme_items = [
        theme_labels[0].as_str(),
        theme_labels[1].as_str(),
        theme_labels[2].as_str(),
    ];
    let theme_control = segmentedcontrol(
        dark,
        &theme_items,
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
        l10n::text(locale, "settings-appearance"),
        col()
            .w_full()
            .child(setting_row(
                l10n::text(locale, "settings-theme"),
                theme_control,
                dark,
            ))
            .child(divider(dark))
            .child(setting_row(
                l10n::text(locale, "settings-accent-color"),
                color_options(s, &k),
                dark,
            ))
            .child(divider(dark))
            .child(setting_row(
                l10n::text(locale, "settings-font"),
                font_select,
                dark,
            ))
            .child(divider(dark))
            .child(setting_row(
                l10n::text(locale, "settings-language"),
                language_select,
                dark,
            )),
        dark,
    );
    let timer = section(
        l10n::text(locale, "settings-timer"),
        col()
            .w_full()
            .child(duration_row(
                "focus-duration",
                l10n::text(locale, "settings-focus-duration"),
                s.settings.focus_minutes,
                1,
                180,
                0,
                locale,
                dark,
                &k,
            ))
            .child(divider(dark))
            .child(duration_row(
                "short-break-duration",
                l10n::text(locale, "settings-short-break-duration"),
                s.settings.short_minutes,
                1,
                60,
                1,
                locale,
                dark,
                &k,
            ))
            .child(divider(dark))
            .child(duration_row(
                "long-break-duration",
                l10n::text(locale, "settings-long-break-duration"),
                s.settings.long_minutes,
                1,
                120,
                2,
                locale,
                dark,
                &k,
            ))
            .child(divider(dark))
            .child(duration_row(
                "long-break-interval",
                l10n::text(locale, "settings-long-break-interval"),
                s.settings.long_interval,
                2,
                12,
                3,
                locale,
                dark,
                &k,
            )),
        dark,
    );
    let speed = l10n::format_speed(locale, s.settings.animation_speed);
    let slider = Slider::new("animation-speed", s.settings.animation_speed)
        .range(0.5..=2.0)
        .step(0.05)
        .width(180.0)
        .label(l10n::text(locale, "settings-animation-speed"))
        .hide_label()
        .value_text(speed.clone())
        .on_change(|state: &mut State, value, _| {
            state.settings.animation_speed = value;
            state.save_settings();
        })
        .build(&k);
    let reduce = Switch::new(s.settings.reduce_motion)
        .label(l10n::text(locale, "settings-reduce-motion"))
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
        l10n::text(locale, "settings-motion"),
        col()
            .w_full()
            .child(setting_row(
                l10n::text(locale, "settings-animation-speed"),
                row()
                    .center_y()
                    .gap(14.0)
                    .child(slider)
                    .child(muted(speed, dark)),
                dark,
            ))
            .child(divider(dark))
            .child(setting_row(
                l10n::text(locale, "settings-reduce-motion"),
                reduce,
                dark,
            )),
        dark,
    );
    let body = col()
        .key("settings-page")
        .w_full()
        .h_full()
        .min_h(0.0)
        .fill(theme::background(dark))
        .child(
            row().w_full().h(62.0).center().child(
                text(l10n::text(locale, "settings-title"))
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
                            .child(timer)
                            .child(motion),
                    ),
                ),
        );
    root(body, layer)
}
