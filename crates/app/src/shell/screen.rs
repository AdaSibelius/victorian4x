//! The management screens, their keys, and their names.

/// A management screen that opens in the docked pane. `M` (map focus) closes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Cabinet,
    Companies,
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
    pub const ALL: [Self; 11] = [
        Self::Cabinet,
        Self::Companies,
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
            Self::Companies => egui::Key::F2,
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

    /// Whether it can list other countries too.
    pub fn has_scope(self) -> bool {
        matches!(
            self,
            Self::Companies | Self::Markets | Self::Production | Self::Logistics | Self::Population
        )
    }

    /// Short label for the top bar.
    pub fn label(self) -> &'static str {
        match self {
            Self::Cabinet => "Cabinet",
            Self::Companies => "Companies",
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
            Self::Cabinet => "Cabinet overview",
            Self::Production => "Production and construction",
            Self::Politics => "Politics and laws",
            Self::Forces => "Designs and forces",
            Self::Diplomacy => "Diplomacy and colonization",
            Self::Research => "Research and event log",
            Self::Companies
            | Self::Markets
            | Self::Logistics
            | Self::Population
            | Self::Treasury => self.label(),
        }
    }
}
