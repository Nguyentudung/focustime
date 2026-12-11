use std::{env, fs, io, path::PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Appearance {
    #[default]
    Auto,
    Light,
    Dark,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Accent {
    #[default]
    Blue,
    Purple,
    Pink,
    Orange,
    Green,
    Gray,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Hash)]
pub enum Locale {
    #[default]
    English,
    Vietnamese,
}

impl Locale {
    pub const SUPPORTED: [Self; 2] = [Self::English, Self::Vietnamese];

    pub fn from_code(code: &str) -> Self {
        match code {
            "vi-VN" => Self::Vietnamese,
            _ => Self::English,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::English => "en-US",
            Self::Vietnamese => "vi-VN",
        }
    }

    pub fn label_key(self) -> &'static str {
        match self {
            Self::English => "language-english",
            Self::Vietnamese => "language-vietnamese",
        }
    }

    pub fn decimal_separator(self) -> char {
        match self {
            Self::English => '.',
            Self::Vietnamese => ',',
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub appearance: Appearance,
    pub accent: Accent,
    pub locale: Locale,
    pub font_family: Option<String>,
    pub focus_minutes: u32,
    pub short_minutes: u32,
    pub long_minutes: u32,
    pub long_interval: u32,
    pub animation_speed: f32,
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
    pub fn load() -> Self {
        Self::path()
            .map(|p| Self::load_from(&p))
            .unwrap_or_default()
    }
    pub fn load_from(path: &std::path::Path) -> Self {
        fs::read_to_string(path)
            .map(|s| Self::parse(&s))
            .unwrap_or_default()
    }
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
                    if let Ok(v) = value.trim().parse::<f32>() {
                        if v.is_finite() && (0.5..=2.0).contains(&v) {
                            s.animation_speed = v;
                        }
                    }
                }
                "reduce_motion" => s.reduce_motion = value.trim() == "true",
                _ => {}
            }
        }
        s
    }
    pub fn save(&self) -> io::Result<()> {
        let path = Self::path().ok_or_else(|| {
            io::Error::new(io::ErrorKind::NotFound, "config directory unavailable")
        })?;
        self.save_to(&path)
    }
    pub fn save_to(&self, path: &std::path::Path) -> io::Result<()> {
        fs::create_dir_all(path.parent().unwrap())?;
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
