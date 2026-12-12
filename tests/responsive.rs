use std::{fs, process::Command};

fn rect_for(tree: &str, key: &str) -> [f32; 4] {
    let elements = tree.split("\"elements\": [").nth(1).expect("elements");
    let key_at = elements
        .find(&format!("\"key\": \"{key}\""))
        .expect("element key");
    let after_key = &elements[key_at..];
    let rect_at = after_key.find("\"rect\": [").expect("element rect") + "\"rect\": [".len();
    let numbers = after_key[rect_at..].split(']').next().unwrap();
    let values: Vec<f32> = numbers
        .split(',')
        .map(|part| part.trim().parse().unwrap())
        .collect();
    values.try_into().unwrap()
}

#[test]
fn compact_and_wide_settings_keep_navigation_and_standard_switch() {
    let dir = std::env::temp_dir().join(format!("focustime-responsive-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let script = dir.join("settings.json");
    fs::write(
        &script,
        r#"[{"t":0.1,"type":"tap","key":"Settings"},{"t":0.3,"type":"scroll","key":"settings-scroll","dy":-600,"dur":0.4}]"#,
    )
    .unwrap();
    for (size, sidebar_width, main_width) in [("600x500", 64.0, 536.0), ("1280x800", 216.0, 1064.0)]
    {
        let tree_path = dir.join(format!("{size}.json"));
        let output = Command::new(env!("CARGO_BIN_EXE_focustime"))
            .env("XDG_CONFIG_HOME", &dir)
            .env("XDG_DATA_HOME", &dir)
            .env("FOCUSTIME_DATA_HOME", &dir)
            .env("LOCALAPPDATA", &dir)
            .args([
                "--script",
                script.to_str().unwrap(),
                "--at",
                "1.2",
                "--size",
                size,
                "--tree",
                tree_path.to_str().unwrap(),
            ])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let tree = fs::read_to_string(tree_path).unwrap();
        assert_eq!(rect_for(&tree, "app-sidebar")[2], sidebar_width);
        assert_eq!(rect_for(&tree, "main-content")[2], main_width);
        let switch = rect_for(&tree, "reduce-motion");
        assert_eq!([switch[2], switch[3]], [54.0, 24.0]);
        assert!(switch[0] >= sidebar_width && switch[0] + switch[2] <= sidebar_width + main_width);
        if size == "600x500" {
            assert!(switch[1] >= 0.0 && switch[1] + switch[3] <= 500.0);
        }
        for page in ["Dashboard", "Timer", "History", "Settings"] {
            assert!(
                tree.contains(&format!("\"key\": \"{page}\"")),
                "missing {page} at {size}"
            );
        }
    }
    fs::remove_dir_all(dir).unwrap();
}
