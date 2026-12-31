//! What a ledger groups its rows by, and which group it lists one by one.

use defs::{BuildingTypeId, GoodId, IndustryId, LinkModeId, NodeId, ProfessionId};

use super::{Scope, ShellState};
use crate::alerts::Part;

/// A group that can be opened. It then takes the place of the list of all groups.
pub trait Opens: Copy + 'static {
    /// Where the shell keeps which one is open.
    fn slot(shell: &mut ShellState) -> &mut Option<Self>;
}

/// The choices for each ledger that has groups. In a new campaign, all but `F2` for the own
/// country start with one row for each group.
#[derive(Clone, Debug, PartialEq)]
pub struct Groups {
    pub open_problem: Option<OpenProblem>,
    pub companies_by: CompaniesBy,
    pub world_companies_by: CompaniesBy,
    pub open_companies: Option<OpenCompanies>,
    pub markets_by: MarketsBy,
    pub open_markets: Option<OpenMarkets>,
    pub buildings_by: BuildingsBy,
    pub open_buildings: Option<OpenBuildings>,
    pub links_by: LinksBy,
    pub open_links: Option<OpenLinks>,
    pub pops_by: PopsBy,
    pub open_pops: Option<OpenPops>,
}

impl Default for Groups {
    fn default() -> Self {
        Self {
            open_problem: None,
            // A dozen rows need no groups.
            companies_by: CompaniesBy::Nothing,
            world_companies_by: CompaniesBy::Industry,
            open_companies: None,
            markets_by: MarketsBy::Good,
            open_markets: None,
            buildings_by: BuildingsBy::Type,
            open_buildings: None,
            links_by: LinksBy::Mode,
            open_links: None,
            pops_by: PopsBy::Profession,
            open_pops: None,
        }
    }
}

impl Groups {
    /// Every row of every ledger, one by one.
    pub fn flat() -> Self {
        Self {
            companies_by: CompaniesBy::Nothing,
            world_companies_by: CompaniesBy::Nothing,
            markets_by: MarketsBy::Nothing,
            buildings_by: BuildingsBy::Nothing,
            links_by: LinksBy::Nothing,
            pops_by: PopsBy::Nothing,
            ..Self::default()
        }
    }

    /// `F2` keeps one choice for the own country and one for the world.
    pub fn companies_by(&mut self, scope: Scope) -> &mut CompaniesBy {
        match scope {
            Scope::Ours => &mut self.companies_by,
            Scope::World => &mut self.world_companies_by,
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

impl Opens for OpenProblem {
    fn slot(shell: &mut ShellState) -> &mut Option<Self> {
        &mut shell.groups.open_problem
    }
}

/// What F2 has one row for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CompaniesBy {
    Industry,
    /// Every company.
    Nothing,
}

/// The companies of one industry. Those that carry freight have none.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OpenCompanies(pub Option<IndustryId>);

impl Opens for OpenCompanies {
    fn slot(shell: &mut ShellState) -> &mut Option<Self> {
        &mut shell.groups.open_companies
    }
}

/// What F3 has one row for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MarketsBy {
    Good,
    Place,
    /// Every good at every place.
    Nothing,
}

/// The markets that F3 lists one by one: those of a good, or those at a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum OpenMarkets {
    Of(GoodId),
    At(NodeId),
}

impl Opens for OpenMarkets {
    fn slot(shell: &mut ShellState) -> &mut Option<Self> {
        &mut shell.groups.open_markets
    }
}

/// What F4 has one row for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BuildingsBy {
    Type,
    Place,
    /// Every building.
    Nothing,
}

/// The buildings that F4 lists one by one: those of a type, or those at a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum OpenBuildings {
    Of(BuildingTypeId),
    At(NodeId),
}

impl Opens for OpenBuildings {
    fn slot(shell: &mut ShellState) -> &mut Option<Self> {
        &mut shell.groups.open_buildings
    }
}

/// What F5 has one row for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LinksBy {
    Mode,
    /// Every link.
    Nothing,
}

/// The links of one mode, such as all railways.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OpenLinks(pub LinkModeId);

impl Opens for OpenLinks {
    fn slot(shell: &mut ShellState) -> &mut Option<Self> {
        &mut shell.groups.open_links
    }
}

/// What F6 has one row for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PopsBy {
    Profession,
    Place,
    /// Every pop.
    Nothing,
}

/// The pops that F6 lists one by one: those of a profession, or those at a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum OpenPops {
    /// Enslaved people are named, and so listed, apart from the free ones of their profession.
    Of(ProfessionId, bool),
    At(NodeId),
}

impl Opens for OpenPops {
    fn slot(shell: &mut ShellState) -> &mut Option<Self> {
        &mut shell.groups.open_pops
    }
}
