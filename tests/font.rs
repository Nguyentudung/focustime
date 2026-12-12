use focustime::font;

use std::{fs, process::Command};

fn style_family(tree: &str, key: &str) -> String {
    let at = tree
        .find(&format!("\"key\": \"{key}\""))
        .expect("text element");
    let rest = &tree[at..];
    let at = rest.find("\"textStyle\": {").expect("text style");
    let rest = &rest[at..];
    let at = rest.find("\"family\": \"").expect("resolved family") + "\"family\": \"".len();
    rest[at..].split('"').next().unwrap().to_owned()
}

fn style_metrics(tree: &str, key: &str) -> String {
    let at = tree
        .find(&format!("\"key\": \"{key}\""))
        .expect("text element");
    let style = &tree[at..];
    let at = style.find("\"textStyle\": {").expect("text style");
    let style = &style[at..];
    let at = style.find("\"italic\": ").expect("style metrics");
    style[at..].split('}').next().unwrap().to_owned()
}

fn render(
    config: &std::path::Path,
    script: Option<&std::path::Path>,
    tree: &std::path::Path,
) -> String {
    let mut command = Command::new(env!("CARGO_BIN_EXE_focustime"));
    command
        .env("XDG_CONFIG_HOME", config)
        .env("XDG_DATA_HOME", config)
        .env("FOCUSTIME_DATA_HOME", config)
        .env("LOCALAPPDATA", config)
        .env("APPDATA", config);
    if let Some(script) = script {
        command.args(["--script", script.to_str().unwrap(), "--at", "1.2"]);
    } else {
        command.args(["--at", "0.7"]);
    }
    let output = command
        .args(["--tree", tree.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    fs::read_to_string(tree).unwrap()
}

#[test]
fn installed_family_names_come_from_rune() {
    let from_rune = rune::text::installed_families()
        .iter()
        .map(|family| family.name().to_owned())
        .collect::<Vec<_>>();
    assert_eq!(font::available_families(), from_rune);
}

#[test]
fn system_font_stack_shapes_vietnamese_text() {
    use rune::text::parley::PositionedLayoutItem;

    if font::available_families().is_empty() {
        return;
    }
    let mut text = rune::text::TextSystem::new(&[], (font::DEFAULT_SANS, font::DEFAULT_MONO));
    let layout = text.layout_rich(
        "Tiếng Việt — Xin chào!",
        &[],
        rune::TextStyle::new(15.0, 400.0),
        1.0,
        None,
    );
    let mut glyphs = 0;
    for line in layout.lines() {
        for item in line.items() {
            if let PositionedLayoutItem::GlyphRun(run) = item {
                for glyph in run.glyphs() {
                    glyphs += 1;
                    assert_ne!(
                        glyph.id, 0,
                        "a Vietnamese glyph is missing from the system fallback stack"
                    );
                }
            }
        }
    }
    assert!(glyphs > 0);
}

#[test]
fn saved_family_resolves_or_falls_back_to_system() {
    assert_eq!(
        rune::text::TextSystem::default().families(),
        (font::DEFAULT_SANS, font::DEFAULT_MONO)
    );
    let available = vec!["Noto Sans".to_owned(), "DejaVu Sans".to_owned()];
    assert_eq!(
        font::resolve_family(Some("noto sans"), &available),
        Some("Noto Sans".to_owned())
    );
    assert_eq!(font::resolve_family(Some("Removed Font"), &available), None);
    assert_eq!(font::resolve_family(None, &available), None);
    assert_eq!(font::sans_stack(None), "Inter");
    assert_eq!(font::sans_stack(Some("  ")), "Inter");
    assert_eq!(
        font::sans_stack(Some("Example, Sans")),
        "\"Example, Sans\", Inter"
    );
    assert_eq!(font::sans_stack(Some("A\"B")), "\"A\\\"B\", Inter");
}

#[test]
fn picker_applies_font_and_restores_it_after_restart() {
    let available = font::available_families();
    let Some(chosen) = available.iter().take(6).find(|name| {
        !name.eq_ignore_ascii_case(font::DEFAULT_SANS)
            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == ' ')
    }) else {
        // A machine with no usable system font offers only System Default.
        return;
    };
    let dir = std::env::temp_dir().join(format!("focustime-font-picker-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let original_tree = render(&dir, None, &dir.join("original.json"));
    assert_eq!(
        style_family(&original_tree, "sidebar-title"),
        font::DEFAULT_SANS
    );
    let original_metrics = style_metrics(&original_tree, "sidebar-title");
    let script = dir.join("choose.json");
    fs::write(
        &script,
        format!(
            "[{{\"t\":0.1,\"type\":\"tap\",\"key\":\"Settings\"}},{{\"t\":0.3,\"type\":\"tap\",\"key\":\"font-family-trigger\"}},{{\"t\":0.6,\"type\":\"tap\",\"key\":\"font-family-option-{chosen}\"}}]"
        ),
    )
    .unwrap();
    let selected_tree = render(&dir, Some(&script), &dir.join("selected.json"));
    assert_eq!(style_family(&selected_tree, "sidebar-title"), *chosen);
    assert_eq!(
        style_metrics(&selected_tree, "sidebar-title"),
        original_metrics
    );
    let saved = fs::read_to_string(dir.join("focustime/settings.conf")).unwrap();
    assert!(saved.contains(&format!("font_family={chosen}\n")));

    let restarted_tree = render(&dir, None, &dir.join("restarted.json"));
    assert_eq!(style_family(&restarted_tree, "sidebar-title"), *chosen);

    let timer_script = dir.join("timer.json");
    fs::write(&timer_script, r#"[{"t":0.1,"type":"tap","key":"Timer"}]"#).unwrap();
    let timer_tree = render(&dir, Some(&timer_script), &dir.join("timer-tree.json"));
    let display = timer_tree
        .find("\"text\": \"25:00\"")
        .expect("timer display");
    assert!(timer_tree[display..].contains(&format!("\"family\": \"{chosen}\"")));

    let default_script = dir.join("default.json");
    fs::write(
        &default_script,
        r#"[{"t":0.1,"type":"tap","key":"Settings"},{"t":0.3,"type":"tap","key":"font-family-trigger"},{"t":0.6,"type":"tap","key":"font-family-option-"}]"#,
    )
    .unwrap();
    let default_tree = render(&dir, Some(&default_script), &dir.join("default-tree.json"));
    assert_eq!(
        style_family(&default_tree, "sidebar-title"),
        font::DEFAULT_SANS
    );
    assert_eq!(
        style_metrics(&default_tree, "sidebar-title"),
        original_metrics
    );
    let saved = fs::read_to_string(dir.join("focustime/settings.conf")).unwrap();
    assert!(saved.contains("font_family=\n"));

    fs::write(
        dir.join("focustime/settings.conf"),
        "font_family=Missing Font\n",
    )
    .unwrap();
    let missing_script = dir.join("settings.json");
    fs::write(
        &missing_script,
        r#"[{"t":0.1,"type":"tap","key":"Settings"}]"#,
    )
    .unwrap();
    let fallback_tree = render(&dir, Some(&missing_script), &dir.join("fallback.json"));
    assert!(fallback_tree.contains("\"text\": \"System Default\""));
    assert_eq!(
        style_family(&fallback_tree, "sidebar-title"),
        font::DEFAULT_SANS
    );
    fs::remove_dir_all(dir).unwrap();
}
