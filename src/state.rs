#[derive(Default)]
pub struct State {
    pub on: bool,
    pub appearance: usize,
    pub timer: crate::timer::Timer,
    pub clock: f64,
    pub navigation: Navigation,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Page {
    #[default]
    Dashboard,
    Timer,
    History,
    Settings,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Navigation {
    pub page: Page,
    pub expanded: bool,
}

impl Default for Navigation {
    fn default() -> Self {
        Self {
            page: Page::Dashboard,
            expanded: true,
        }
    }
}

impl Navigation {
    pub fn select(&mut self, page: Page) {
        self.page = page;
    }
    pub fn toggle(&mut self) {
        self.expanded = !self.expanded;
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum TypeButton {
    #[default]
    Default,
    Outline,
    Secondary,
    Ghost,
    Destructive,
}
