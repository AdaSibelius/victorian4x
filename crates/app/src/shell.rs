//! Which parts of the single-window shell are open. Holds no simulation state.

/// A management screen that opens in the docked pane. `F2` (map focus) is not one: it closes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Cabinet,
    Markets,
    Production,
    Logistics,
    Population,
    Politics,
    Treasury,
    Forces,
    Diplomacy,
    Research,
}

impl Screen {
    pub const ALL: [Self; 10] = [
        Self::Cabinet,
        Self::Markets,
        Self::Production,
        Self::Logistics,
        Self::Population,
        Self::Politics,
        Self::Treasury,
        Self::Forces,
        Self::Diplomacy,
        Self::Research,
    ];

    pub fn key(self) -> egui::Key {
        match self {
            Self::Cabinet => egui::Key::F1,
            Self::Markets => egui::Key::F3,
            Self::Production => egui::Key::F4,
            Self::Logistics => egui::Key::F5,
            Self::Population => egui::Key::F6,
            Self::Politics => egui::Key::F7,
            Self::Treasury => egui::Key::F8,
            Self::Forces => egui::Key::F9,
            Self::Diplomacy => egui::Key::F10,
            Self::Research => egui::Key::F11,
        }
    }

    /// Short label for the top bar.
    pub fn label(self) -> &'static str {
        match self {
            Self::Cabinet => "Cabinet",
            Self::Markets => "Markets",
            Self::Production => "Production",
            Self::Logistics => "Logistics",
            Self::Population => "Population",
            Self::Politics => "Politics",
            Self::Treasury => "Treasury",
            Self::Forces => "Forces",
            Self::Diplomacy => "Diplomacy",
            Self::Research => "Research",
        }
    }

    /// Full name from the design brief.
    pub fn title(self) -> &'static str {
        match self {
            Self::Cabinet => "Cabinet Overview",
            Self::Production => "Production & Construction",
            Self::Politics => "Politics & Laws",
            Self::Forces => "Designs & Forces",
            Self::Diplomacy => "Diplomacy & Colonization",
            Self::Research => "Research & Event Log",
            Self::Markets | Self::Logistics | Self::Population | Self::Treasury => self.label(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MapLens {
    Political,
    Price,
    Shortage,
    FreightLoad,
    StandardOfLiving,
    Military,
}

impl MapLens {
    pub const ALL: [Self; 6] = [
        Self::Political,
        Self::Price,
        Self::Shortage,
        Self::FreightLoad,
        Self::StandardOfLiving,
        Self::Military,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Political => "Political / Ownership",
            Self::Price => "Price of Good",
            Self::Shortage => "Shortage",
            Self::FreightLoad => "Freight Load",
            Self::StandardOfLiving => "Standard of Living",
            Self::Military => "Military Supply / Fronts",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DockSide {
    Beside,
    Below,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShellState {
    /// The screen in the docked pane; `None` shows the map full-screen.
    pub docked: Option<Screen>,
    pub dock_side: DockSide,
    pub lens: MapLens,
    pub inspector_open: bool,
    pub event_log_open: bool,
    pub watch_list_open: bool,
    pub overlay_open: bool,
    pub sim_stopped: bool,
}

impl Default for ShellState {
    fn default() -> Self {
        Self {
            docked: None,
            dock_side: DockSide::Beside,
            lens: MapLens::Political,
            inspector_open: false,
            event_log_open: true,
            watch_list_open: false,
            overlay_open: false,
            sim_stopped: false,
        }
    }
}

impl ShellState {
    /// Open a screen in the docked pane, or close the pane if it already shows that screen.
    pub fn toggle_screen(&mut self, screen: Screen) {
        self.docked = (self.docked != Some(screen)).then_some(screen);
    }
}
