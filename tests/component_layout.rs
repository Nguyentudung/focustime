use std::{fs, process::Command};

#[test]
fn shared_page_surfaces_and_settings_groups_render_in_both_themes() {
    let dir = std::env::temp_dir().join(format!("focustime-ui-components-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    for (theme, background) in [("light", "#f4f4f6ff"), ("dark", "#18181aff")] {
        for (page, page_key) in [
            ("Dashboard", "overview-page"),
            ("History", "history-page"),
            ("Timer", "timer-page"),
            ("Settings", "settings-page"),
        ] {
            let script = dir.join(format!("{theme}-{page}-script.json"));
            let tree = dir.join(format!("{theme}-{page}.json"));
            fs::write(
                &script,
                format!(r#"[{{"t":0.1,"type":"tap","key":"{page}"}}]"#),
            )
            .unwrap();
            let output = Command::new(env!("CARGO_BIN_EXE_focustime"))
                .env("XDG_CONFIG_HOME", &dir)
                .env("XDG_DATA_HOME", &dir)
                .env("FOCUSTIME_DATA_HOME", &dir)
                .env("LOCALAPPDATA", &dir)
                .args([
                    "--theme",
                    theme,
                    "--size",
                    "1080x660",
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
            let rendered = fs::read_to_string(tree).unwrap();
            let elements = rendered.split("\"elements\": [").nth(1).unwrap();
            let key = format!("\"key\": \"{page_key}\"");
            let start = elements.find(&key).expect("page surface");
            let element_start = elements[..start].rfind('{').unwrap();
            let element_end = start + elements[start..].find('}').unwrap();
            let page_element = &elements[element_start..element_end];
            assert!(page_element.contains(&format!("\"fill\": \"{background}\"")));
            if page == "Settings" {
                for heading in ["Appearance", "Timer", "Motion"] {
                    assert!(rendered.contains(&format!("\"text\": \"{heading}\"")));
                }
                for control in ["font-family-trigger", "language-trigger", "reduce-motion"] {
                    assert!(rendered.contains(&format!("\"key\": \"{control}\"")));
                }
            }
        }
    }
    fs::remove_dir_all(dir).unwrap();
}
