use rune::Color;

pub fn background(dark: bool) -> Color {
    if dark {
        // #18181A
        Color::p3(24.0 / 255.0, 24.0 / 255.0, 26.0 / 255.0)
    } else {
        // #FAFAFA
        Color::p3(250.0 / 255.0, 250.0 / 255.0, 250.0 / 255.0)
    }
}

pub fn surface(dark: bool) -> Color {
    if dark {
        // #232323
        Color::p3(35.0 / 255.0, 35.0 / 255.0, 35.0 / 255.0)
    } else {
        // #FFFFFF
        Color::WHITE
    }
}

pub fn elevated(dark: bool) -> Color {
    if dark {
        // #28272A
        Color::p3(40.0 / 255.0, 39.0 / 255.0, 42.0 / 255.0)
    } else {
        surface(false)
    }
}

pub fn active_surface(dark: bool) -> Color {
    if dark {
        // #404044
        Color::p3(64.0 / 255.0, 64.0 / 255.0, 68.0 / 255.0)
    } else {
        Color::p3(228.0 / 255.0, 228.0 / 255.0, 231.0 / 255.0)
    }
}

pub fn text(dark: bool) -> Color {
    if dark {
        // #FFFFFF
        Color::WHITE
    } else {
        // #18181B
        Color::p3(24.0 / 255.0, 24.0 / 255.0, 27.0 / 255.0)
    }
}

pub fn primary(dark: bool) -> Color {
    if dark {
        // #705EFF
        Color::p3(112.0 / 255.0, 94.0 / 255.0, 255.0 / 255.0)
    } else {
        // #2196F3
        Color::p3(33.0 / 255.0, 150.0 / 255.0, 243.0 / 255.0)
    }
}

pub fn secondary(dark: bool) -> Color {
    active_surface(dark)
}

pub fn outline(dark: bool) -> Color {
    if dark {
        // #A1A1AA
        Color::p3(161.0 / 255.0, 161.0 / 255.0, 170.0 / 255.0)
    } else {
        // #71717A
        Color::p3(113.0 / 255.0, 113.0 / 255.0, 122.0 / 255.0)
    }
}

pub fn destructive(dark: bool) -> Color {
    if dark {
        // #EF4444
        Color::p3(239.0 / 255.0, 68.0 / 255.0, 68.0 / 255.0)
    } else {
        // #DC2626
        Color::p3(220.0 / 255.0, 38.0 / 255.0, 38.0 / 255.0)
    }
}

pub fn neutral(dark: bool) -> Color {
    secondary(dark)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dark_surfaces_have_distinct_hierarchy_and_neutral_selection() {
        assert!(background(true).luminance() < surface(true).luminance());
        assert!(surface(true).luminance() < elevated(true).luminance());
        assert!(elevated(true).luminance() < active_surface(true).luminance());
        assert_ne!(active_surface(true), primary(true));
        assert_eq!(text(true), Color::WHITE);
    }
}
