use rune::Color;

pub fn background(dark: bool) -> Color {
    if dark {
        // #18181B
        Color::p3(24.0 / 255.0, 24.0 / 255.0, 27.0 / 255.0)
    } else {
        // #FAFAFA
        Color::p3(250.0 / 255.0, 250.0 / 255.0, 250.0 / 255.0)
    }
}

pub fn surface(dark: bool) -> Color {
    if dark {
        // #27272A
        Color::p3(39.0 / 255.0, 39.0 / 255.0, 42.0 / 255.0)
    } else {
        // #FFFFFF
        Color::WHITE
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
        // #FA3518
        Color::p3(250.0 / 255.0, 53.0 / 255.0, 24.0 / 255.0)
    } else {
        // #B26CFF
        Color::p3(178.0 / 255.0, 108.0 / 255.0, 255.0 / 255.0)
    }
}

pub fn neutral(dark: bool) -> Color {
    if dark {
        // #3F3F46
        Color::p3(63.0 / 255.0, 63.0 / 255.0, 70.0 / 255.0)
    } else {
        // #E4E4E7
        Color::p3(228.0 / 255.0, 228.0 / 255.0, 231.0 / 255.0)
    }
}
