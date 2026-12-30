//! What the player has opened, selected, and pinned. Holds no simulation state.

mod screen;

use defs::GoodId;

use crate::alerts::{Part, ProblemLog};
use crate::designer::DesignerDraft;
use crate::history::NavHistory;
use crate::negotiation::Negotiation;
use crate::selection::Selection;
use crate::talks::{DiplomacyPage, Talks};

pub use screen::Screen;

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

/// Whose rows the ledgers list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    Ours,
    World,
}

/// Category filter for the bottom Event Log strip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventFilter {
    All,
    Interrupts,
    Alerts,
    Orders,
}

impl EventFilter {
    pub const ALL: [Self; 4] = [Self::All, Self::Interrupts, Self::Alerts, Self::Orders];

    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Interrupts => "Interrupts",
            Self::Alerts => "Alerts",
            Self::Orders => "Orders",
        }
    }
}

/// Which alerts F1 lists one by one, instead of one row for each kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpenProblem {
    pub kind: &'static str,
    /// Only this good or type of building, place by place.
    pub part: Option<Part>,
}

/// Schematic map viewport transform (world units to screen points).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MapCamera {
    /// World coordinate shown at the center of the map canvas.
    pub center: egui::Pos2,
    /// Screen points per world unit.
    pub zoom: f32,
    /// Set once auto-fit has initialized `center` and `zoom` to the scenario bounds.
    pub fitted: bool,
}

impl Default for MapCamera {
    fn default() -> Self {
        Self {
            center: egui::Pos2::ZERO,
            zoom: 4.0,
            fitted: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ShellState {
    /// The screen in the docked pane; `None` shows the map full-screen.
    pub docked: Option<Screen>,
    pub dock_side: DockSide,
    pub lens: MapLens,
    /// Good displayed by [`MapLens::Price`]; falls back to the first good in `Defs`.
    pub price_good: Option<GoodId>,
    pub map_camera: MapCamera,
    pub scope: Scope,
    /// What the Inspector shows.
    pub selection: Option<Selection>,
    pub history: NavHistory,
    /// The Watch List, oldest first.
    pub pins: Vec<Selection>,
    pub inspector_open: bool,
    pub event_log_open: bool,
    pub event_filter: EventFilter,
    pub event_search: String,
    /// Whether the event log tells of pacts between other countries.
    pub foreign_pacts: bool,
    pub problems: ProblemLog,
    pub open_problem: Option<OpenProblem>,
    pub watch_list_open: bool,
    pub palette_open: bool,
    pub palette_query: String,
    pub palette_index: usize,
    pub audio_muted: bool,
    pub overlay_open: bool,
    pub sim_stopped: bool,
    pub designer: DesignerDraft,
    pub negotiation: Negotiation,
    pub diplomacy_page: DiplomacyPage,
    pub talks: Talks,
}

impl Default for ShellState {
    fn default() -> Self {
        Self {
            docked: None,
            dock_side: DockSide::Beside,
            lens: MapLens::Political,
            price_good: None,
            map_camera: MapCamera::default(),
            scope: Scope::Ours,
            selection: None,
            history: NavHistory::default(),
            pins: Vec::new(),
            inspector_open: false,
            event_log_open: true,
            event_filter: EventFilter::All,
            event_search: String::new(),
            foreign_pacts: false,
            problems: ProblemLog::default(),
            open_problem: None,
            watch_list_open: false,
            palette_open: false,
            palette_query: String::new(),
            palette_index: 0,
            audio_muted: false,
            overlay_open: false,
            sim_stopped: false,
            designer: DesignerDraft::default(),
            negotiation: Negotiation::default(),
            diplomacy_page: DiplomacyPage::default(),
            talks: Talks::default(),
        }
    }
}

impl ShellState {
    /// Open a screen in the docked pane, or close the pane if it already shows that screen.
    pub fn toggle_screen(&mut self, screen: Screen) {
        self.docked = (self.docked != Some(screen)).then_some(screen);
    }

    /// Show something in the Inspector and push it onto navigation history.
    pub fn select(&mut self, selection: impl Into<Selection>) {
        let selection = selection.into();
        self.selection = Some(selection);
        self.history.push(selection);
        self.inspector_open = true;
    }

    pub fn navigate_back(&mut self) -> bool {
        let Some(selection) = self.history.back() else {
            return false;
        };
        self.selection = Some(selection);
        self.inspector_open = true;
        true
    }

    pub fn navigate_forward(&mut self) -> bool {
        let Some(selection) = self.history.forward() else {
            return false;
        };
        self.selection = Some(selection);
        self.inspector_open = true;
        true
    }

    pub fn open_palette(&mut self) {
        self.palette_open = true;
        self.palette_query.clear();
        self.palette_index = 0;
    }

    pub fn close_palette(&mut self) {
        self.palette_open = false;
        self.palette_query.clear();
        self.palette_index = 0;
    }

    /// Put something on the Watch List, or take it off again.
    pub fn toggle_pin(&mut self, selection: Selection) {
        match self.pins.iter().position(|pin| *pin == selection) {
            Some(index) => {
                self.pins.remove(index);
            }
            None => {
                self.pins.push(selection);
                self.watch_list_open = true;
            }
        }
    }
}
