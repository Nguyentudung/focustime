use rune::Color;

pub fn background(dark: bool) -> Color {
    if dark {
        Color::p3(24.0 / 255.0, 24.0 / 255.0, 27.0 / 255.0)
    } else {
        Color::p3(250.0 / 255.0, 250.0 / 255.0, 250.0 / 255.0)
    }
}

pub fn surface(dark: bool) -> Color {
    if dark {
        Color::p3(39.0 / 255.0, 39.0 / 255.0, 42.0 / 255.0)
    } else {
        Color::WHITE
    }
}

pub fn text(dark: bool) -> Color {
    if dark {
        Color::WHITE
    } else {
        Color::p3(24.0 / 255.0, 24.0 / 255.0, 27.0 / 255.0)
    }
}
