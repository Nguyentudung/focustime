use std::{fs, path::Path, process::Command};

fn element<'a>(tree: &'a str, key: &str) -> &'a str {
    let elements = tree.split("\"elements\": [").nth(1).expect("elements");
    let at = elements
        .find(&format!("\"key\": \"{key}\""))
        .expect("element key");
    let start = elements[..at].rfind('{').expect("element start");
    let mut depth = 0;
    let mut end = None;
    for (offset, character) in elements[start..].char_indices() {
        match character {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    end = Some(start + offset + 1);
                    break;
                }
            }
            _ => {}
        }
    }
    let end = end.expect("element end");
    &elements[start..end]
}

fn rect(element: &str) -> [f32; 4] {
    let at = element.find("\"rect\": [").expect("rect") + "\"rect\": [".len();
    element[at..]
        .split(']')
        .next()
        .unwrap()
        .split(',')
        .map(|value| value.trim().parse::<f32>().unwrap())
        .collect::<Vec<_>>()
        .try_into()
        .unwrap()
}

fn text_rect(tree: &str, value: &str) -> [f32; 4] {
    let elements = tree.split("\"elements\": [").nth(1).expect("elements");
    let at = elements
        .find(&format!("\"text\": \"{value}\""))
        .expect("text");
    rect(&elements[elements[..at].rfind('{').expect("text element")..])
}

fn render(dir: &Path, theme: &str, size: &str, script: &Path, tree: &Path) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_focustime"))
        .env("XDG_CONFIG_HOME", dir)
        .env("XDG_DATA_HOME", dir)
        .env("FOCUSTIME_DATA_HOME", dir)
        .env("LOCALAPPDATA", dir)
        .env("APPDATA", dir)
        .args([
            "--theme",
            theme,
            "--size",
            size,
            "--script",
            script.to_str().unwrap(),
            "--at",
            "1",
            "--tree",
            tree.to_str().unwrap(),
        ])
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
fn both_select_popups_match_their_triggers_in_both_themes_and_window_sizes() {
    let root = std::env::temp_dir().join(format!("focustime-select-look-{}", std::process::id()));
    for theme in ["light", "dark"] {
        let dir = root.join(theme);
        fs::create_dir_all(dir.join("focustime")).unwrap();
        fs::write(
            dir.join("focustime/settings.conf"),
            format!("appearance={theme}\nlocale=en-US\n"),
        )
        .unwrap();
        for select in ["font-family", "language"] {
            for (case, size, viewport_width, viewport_height, resize_event) in [
                ("compact", "600x500", 600.0, 500.0, ""),
                ("wide", "1080x660", 1080.0, 660.0, ""),
                (
                    "resized",
                    "1080x660",
                    600.0,
                    500.0,
                    r#",{"t":0.6,"type":"resize","dw":-480,"dh":-160,"dur":0.3}"#,
                ),
            ] {
                let script = dir.join(format!("{select}-{case}-script.json"));
                fs::write(
                    &script,
                    format!(
                        r#"[{{"t":0.1,"type":"tap","key":"Settings"}},{{"t":0.3,"type":"tap","key":"{select}-trigger"}}{resize_event}]"#
                    ),
                )
                .unwrap();
                let tree = render(
                    &dir,
                    theme,
                    size,
                    &script,
                    &dir.join(format!("{select}-{case}-tree.json")),
                );
                let trigger = element(&tree, &format!("{select}-trigger"));
                let popup = element(&tree, &format!("{select}-content"));
                let trigger_rect = rect(trigger);
                let popup_rect = rect(popup);
                let label_rect = text_rect(
                    &tree,
                    if select == "font-family" {
                        "Font"
                    } else {
                        "Language"
                    },
                );
                assert!(trigger_rect[2] > 0.0);
                assert_eq!(trigger_rect[3], 28.0);
                let center_difference =
                    trigger_rect[1] + trigger_rect[3] / 2.0 - label_rect[1] - label_rect[3] / 2.0;
                assert!((center_difference + 2.0).abs() < 0.05);
                assert_eq!(popup_rect[2], trigger_rect[2]);
                assert_eq!(popup_rect[0], trigger_rect[0]);
                assert!(popup_rect[0] >= 0.0 && popup_rect[0] + popup_rect[2] <= viewport_width);
                assert!(popup_rect[1] >= 0.0 && popup_rect[1] + popup_rect[3] <= viewport_height);
                assert_eq!(
                    popup_rect[0] + popup_rect[2],
                    trigger_rect[0] + trigger_rect[2]
                );
                assert!(popup.contains("\"radius\": 10.0"));
                assert!(popup.contains("\"blur\": 14.0"));
                assert!(popup.contains("\"spread\": 0.75"));
                let expected_fill = if theme == "light" {
                    "\"fill\": \"#ffffffff\""
                } else {
                    "\"fill\": \"#313033ff\""
                };
                assert!(popup.contains(expected_fill), "{theme} {select}: {popup}");
                let first_option = if select == "language" {
                    "language-option-en-US"
                } else {
                    "font-family-option-"
                };
                assert_eq!(rect(element(&tree, first_option))[3], 34.0);
            }
        }
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn keyboard_choice_and_dismissal_keep_language_state_consistent() {
    let dir = std::env::temp_dir().join(format!("focustime-select-keys-{}", std::process::id()));
    fs::create_dir_all(dir.join("focustime")).unwrap();
    let config = dir.join("focustime/settings.conf");
    fs::write(&config, "appearance=dark\nlocale=en-US\n").unwrap();
    let script = dir.join("choose.json");
    fs::write(
        &script,
        r#"[{"t":0.1,"type":"tap","key":"Settings"},{"t":0.3,"type":"tap","key":"language-trigger"},{"t":0.5,"type":"key","name":"ArrowDown"},{"t":0.6,"type":"key","name":"ArrowDown"},{"t":0.7,"type":"key","name":"Enter"}]"#,
    )
    .unwrap();
    let chosen = render(&dir, "dark", "600x500", &script, &dir.join("chosen.json"));
    assert!(
        fs::read_to_string(&config)
            .unwrap()
            .contains("locale=vi-VN\n")
    );
    assert!(!chosen.contains("\"key\": \"language-content\""));
    assert!(chosen.contains("\"text\": \"Tiếng Việt\""));

    for (name, dismissal) in [
        ("escape", r#"{"t":0.5,"type":"key","name":"Escape"}"#),
        ("outside", r#"{"t":0.5,"type":"tap","x":500,"y":450}"#),
    ] {
        fs::write(&config, "appearance=dark\nlocale=en-US\n").unwrap();
        let script = dir.join(format!("{name}.json"));
        fs::write(
            &script,
            format!(
                r#"[{{"t":0.1,"type":"tap","key":"Settings"}},{{"t":0.3,"type":"tap","key":"language-trigger"}},{dismissal}]"#
            ),
        )
        .unwrap();
        let tree = render(
            &dir,
            "dark",
            "600x500",
            &script,
            &dir.join(format!("{name}-tree.json")),
        );
        assert!(!tree.contains("\"key\": \"language-content\""));
        assert!(
            fs::read_to_string(&config)
                .unwrap()
                .contains("locale=en-US\n")
        );
    }
    fs::remove_dir_all(dir).unwrap();
}
