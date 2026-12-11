//! Persisted user preferences and bounded configuration parsing.

use std::{env, fs, io, path::PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
/// Preferred application appearance; Auto follows Rune’s system setting.
pub enum Appearance {
    #[default]
    /// Follow the operating system.
    Auto,
    /// Always use the light palette.
    Light,
    /// Always use the dark palette.
    Dark,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
/// Available accent palettes for interactive controls.
pub enum Accent {
    #[default]
    /// Blue accent.
    Blue,
    /// Purple accent.
    Purple,
    /// Pink accent.
    Pink,
    /// Orange accent.
    Orange,
    /// Green accent.
    Green,
    /// Gray accent.
    Gray,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Hash)]
/// Supported application languages.
pub enum Locale {
    #[default]
    /// US English catalog.
    English,
    /// Vietnamese catalog.
    Vietnamese,
}

impl Locale {
    /// Languages registered in the Fluent catalog and language picker.
    pub const SUPPORTED: [Self; 2] = [Self::English, Self::Vietnamese];

    /// Parses a saved locale code, falling back to English.
    pub fn from_code(code: &str) -> Self {
        match code {
            "vi-VN" => Self::Vietnamese,
            _ => Self::English,
        }
    }

    /// Returns the locale identifier stored in settings.
    pub fn code(self) -> &'static str {
        match self {
            Self::English => "en-US",
            Self::Vietnamese => "vi-VN",
        }
    }

    /// Returns the Fluent key for this language’s picker label.
    pub fn label_key(self) -> &'static str {
        match self {
            Self::English => "language-english",
            Self::Vietnamese => "language-vietnamese",
        }
    }

    /// Returns the punctuation used in the motion-speed display.
    pub fn decimal_separator(self) -> char {
        match self {
            Self::English => '.',
            Self::Vietnamese => ',',
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
/// Validated preferences persisted in a plain-text config file.
pub struct Settings {
    /// System, Light, or Dark appearance.
    pub appearance: Appearance,
    /// Accent used by active controls.
    pub accent: Accent,
    /// Language applied to active UI strings.
    pub locale: Locale,
    /// Selected installed sans family, or System Default.
    pub font_family: Option<String>,
    /// Focus duration in minutes, bounded to 1–180 when loaded.
    pub focus_minutes: u32,
    /// Short-break duration in minutes, bounded to 1–60 when loaded.
    pub short_minutes: u32,
    /// Long-break duration in minutes, bounded to 1–120 when loaded.
    pub long_minutes: u32,
    /// Focus sessions per long break, bounded to 2–12 when loaded.
    pub long_interval: u32,
    /// Control animation multiplier, bounded to 0.5–2.0 when loaded.
    pub animation_speed: f32,
    /// Whether Rune Kit control transitions are shortened.
    pub reduce_motion: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            appearance: Appearance::Auto,
            accent: Accent::Blue,
            locale: Locale::English,
            font_family: None,
            focus_minutes: 25,
            short_minutes: 5,
            long_minutes: 15,
            long_interval: 4,
            animation_speed: 1.0,
            reduce_motion: false,
        }
    }
}

impl Settings {
    /// Finds the platform config path, or `None` without a usable base directory.
    pub fn path() -> Option<PathBuf> {
        #[cfg(target_os = "windows")]
        let base = env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| env::var_os("APPDATA").map(PathBuf::from))
            .or_else(|| {
                env::var_os("USERPROFILE")
                    .map(|home| PathBuf::from(home).join("AppData").join("Roaming"))
            })?;
        #[cfg(not(target_os = "windows"))]
        let base = env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
        Some(base.join("focustime").join("settings.conf"))
    }
    /// Loads saved settings, using defaults if the path or file is unavailable.
    pub fn load() -> Self {
        Self::path()
            .map(|p| Self::load_from(&p))
            .unwrap_or_default()
    }
    /// Loads a specific file; read failures fall back to defaults.
    pub fn load_from(path: &std::path::Path) -> Self {
        fs::read_to_string(path)
            .map(|s| Self::parse(&s))
            .unwrap_or_default()
    }
    /// Parses recognized `key=value` lines and defaults invalid values.
    /// Later occurrences of a key take precedence.
    pub fn parse(input: &str) -> Self {
        let mut s = Self::default();
        for line in input.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            match key.trim() {
                "appearance" => {
                    s.appearance = match value.trim() {
                        "light" => Appearance::Light,
                        "dark" => Appearance::Dark,
                        _ => Appearance::Auto,
                    }
                }
                "accent" => {
                    s.accent = match value.trim() {
                        "purple" => Accent::Purple,
                        "pink" => Accent::Pink,
                        "orange" => Accent::Orange,
                        "green" => Accent::Green,
                        "gray" => Accent::Gray,
                        _ => Accent::Blue,
                    }
                }
                "font_family" => {
                    let family = value.trim();
                    s.font_family = (!family.is_empty()).then(|| family.to_owned());
                }
                "locale" => s.locale = Locale::from_code(value.trim()),
                "focus_minutes" => s.focus_minutes = bounded(value, 1, 180, s.focus_minutes),
                "short_minutes" => s.short_minutes = bounded(value, 1, 60, s.short_minutes),
                "long_minutes" => s.long_minutes = bounded(value, 1, 120, s.long_minutes),
                "long_interval" => s.long_interval = bounded(value, 2, 12, s.long_interval),
                "animation_speed" => {
                    if let Ok(v) = value.trim().parse::<f32>()
                        && v.is_finite()
                        && (0.5..=2.0).contains(&v)
                    {
                        s.animation_speed = v;
                    }
                }
                "reduce_motion" => s.reduce_motion = value.trim() == "true",
                _ => {}
            }
        }
        s
    }
    /// Saves to the platform config path.
    ///
    /// # Errors
    /// Returns an error if the config path is unavailable or writing fails.
    pub fn save(&self) -> io::Result<()> {
        let path = Self::path().ok_or_else(|| {
            io::Error::new(io::ErrorKind::NotFound, "config directory unavailable")
        })?;
        self.save_to(&path)
    }
    /// Writes a config file through a sibling temporary file.
    /// Windows replacement removes an existing destination before rename.
    ///
    /// # Errors
    /// Returns directory creation, write, removal, or rename errors.
    ///
    pub fn save_to(&self, path: &std::path::Path) -> io::Result<()> {
        let parent = path.parent().ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "settings path has no parent")
        })?;
        fs::create_dir_all(parent)?;
        let tmp = path.with_extension("tmp");
        fs::write(
            &tmp,
            format!(
                "appearance={}\naccent={}\nlocale={}\nfont_family={}\nfocus_minutes={}\nshort_minutes={}\nlong_minutes={}\nlong_interval={}\nanimation_speed={:.2}\nreduce_motion={}\n",
                match self.appearance {
                    Appearance::Auto => "auto",
                    Appearance::Light => "light",
                    Appearance::Dark => "dark",
                },
                match self.accent {
                    Accent::Blue => "blue",
                    Accent::Purple => "purple",
                    Accent::Pink => "pink",
                    Accent::Orange => "orange",
                    Accent::Green => "green",
                    Accent::Gray => "gray",
                },
                self.locale.code(),
                self.font_family.as_deref().unwrap_or(""),
                self.focus_minutes,
                self.short_minutes,
                self.long_minutes,
                self.long_interval,
                self.animation_speed,
                self.reduce_motion
            ),
        )?;
        // Windows rename does not replace an existing destination.
        #[cfg(target_os = "windows")]
        if path.exists() {
            fs::remove_file(path)?;
        }
        fs::rename(tmp, path)
    }
}

fn bounded(value: &str, min: u32, max: u32, default: u32) -> u32 {
    value
        .trim()
        .parse::<u32>()
        .ok()
        .filter(|v| (min..=max).contains(v))
        .unwrap_or(default)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsing_accepts_boundaries_and_rejects_non_finite_or_out_of_range_values() {
        let valid = Settings::parse(
            "focus_minutes=180\nshort_minutes=1\nlong_minutes=120\nlong_interval=12\nanimation_speed=0.5\n",
        );
        assert_eq!(
            (valid.focus_minutes, valid.short_minutes, valid.long_minutes),
            (180, 1, 120)
        );
        assert_eq!(valid.long_interval, 12);
        assert_eq!(valid.animation_speed, 0.5);
        let invalid = Settings::parse(
            "focus_minutes=181\nshort_minutes=-1\nlong_minutes=NaN\nlong_interval=1\nanimation_speed=inf\n",
        );
        assert_eq!(invalid, Settings::default());
    }

    #[test]
    fn loading_missing_file_uses_defaults_and_saving_to_directory_returns_error() {
        let dir =
            std::env::temp_dir().join(format!("focustime-settings-unit-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        assert_eq!(
            Settings::load_from(&dir.join("missing.conf")),
            Settings::default()
        );
        assert!(Settings::default().save_to(&dir).is_err());
        fs::remove_dir_all(dir).unwrap();
    }
}
