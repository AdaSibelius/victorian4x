//! What the companies of a country build and buy, and which new ones its owners found.

use defs::{BuildingId, CompanyId, CountryId, Defs, IndustryId, NodeId, Rate, Work, WorldCommand};

use super::industry::{is_under_way, Plan};
use crate::command;
use crate::economy::{self, companies, Roster};
use crate::government::business_terms;
use crate::state::{Companies, State};

/// Somewhere that a company could grow.
enum Growth {
    /// A new level, by its position among the plans.
    Level(usize),
    Takeover(BuildingId),
}

/// Every company starts at most one thing at a time. The levels they choose leave `plans`, and so
/// do those that nobody but a company may build.
pub(super) fn grow(
    state: &mut State,
    defs: &Defs,
    roster: &Roster,
    country: CountryId,
    plans: &mut Vec<Plan>,
) {
    widen_full_link(state, defs, roster, country);
    if defs.companies.founding.rivals == 0 {
        return;
    }
    for company in open_companies(state, country) {
        if !state
            .companies
            .projects
            .values()
            .any(|backer| *backer == company)
        {
            expand(state, defs, roster, (country, company), plans);
        }
    }
    found(state, defs, roster, country);
    plans.retain(|plan| is_open_to_all(state, defs, roster, country, plan));
}

/// Whether owners and states may build it: a level of an independent business, or a new one in an
/// industry without a charter.
fn is_open_to_all(
    state: &State,
    defs: &Defs,
    roster: &Roster,
    country: CountryId,
    plan: &Plan,
) -> bool {
    let Some((node, building_type)) = plan.site() else {
        return true;
    };
    match roster.building_at(state, node, building_type) {
        Some(building) => !state.companies.sites.contains_key(&building),
        None => companies::chartered(state, defs, country, building_type).is_none(),
    }
}

/// Companies with an industry whose home is in the country.
pub(super) fn open_companies(state: &State, country: CountryId) -> Vec<CompanyId> {
    let companies = &state.companies;
    let ids = companies.home.ids().filter(|id| {
        companies.industry[*id].is_some()
            && companies.is_open(*id)
            && state.country_of(*id) == Some(country)
    });
    ids.collect()
}

/// The carrier of a country works on its fullest link once that has too little room.
fn widen_full_link(state: &mut State, defs: &Defs, roster: &Roster, country: CountryId) {
    let carrier = Companies::carrier(country);
    if state
        .companies
        .projects
        .values()
        .any(|backer| *backer == carrier)
    {
        return;
    }
    let full = defs.scenario.links.ids().filter_map(|link| {
        let def = &defs.scenario.links[link];
        let rules = defs.companies.carried(def.mode)?;
        let known = &state.countries.techs[country];
        let may = rules.widened_with.is_none_or(|tech| known.contains(&tech));
        let mut ends = [def.from, def.to].into_iter();
        let node = ends.find(|node| state.governor(*node) == Some(country))?;
        let load = economy::link_load(defs, state, link);
        let free = load >= defs.companies.carriers.widen_at
            && !is_under_way(state, Work::Link(link), None);
        let command = WorldCommand::UpgradeLink {
            country,
            node,
            link,
        };
        (may && free && command::check(state, defs, command).is_ok()).then_some((link, node, load))
    });
    // Rushes are short. What the carrier saves in one is there for the next.
    let Some((link, node, _)) = full.max_by(|(_, _, a), (_, _, b)| a.total_cmp(b)) else {
        return;
    };
    let cost = economy::upgrade_outlay(state, defs, roster, node, link);
    let own = cost * (1.0 - state.countries.rates[country][Rate::Subsidy]);
    if companies::pay_for(state, defs, roster, carrier, own) {
        companies::start_project(state, defs, carrier, (node, Work::Link(link)), cost);
    }
}

/// Of all that it can pay for, a company chooses what pays for itself the soonest. If it can pay for
/// nothing, it saves for that.
fn expand(
    state: &mut State,
    defs: &Defs,
    roster: &Roster,
    (country, company): (CountryId, CompanyId),
    plans: &mut Vec<Plan>,
) {
    let mut options = levels(state, defs, roster, (country, company), plans);
    options.extend(takeovers(state, defs, roster, (country, company)));
    let most = defs.companies.growth.payback_weeks;
    options.retain(|(_, _, weeks)| *weeks <= most);
    options.sort_by(|(_, _, a), (_, _, b)| a.total_cmp(b));
    state.companies.saving[company] = 0.0;
    let within =
        |(_, cost, _): &&(Growth, f64, f64)| companies::can_raise(state, defs, company, *cost);
    let Some((growth, cost, _)) = options.iter().find(within).or(options.first()) else {
        return;
    };
    if !companies::pay_for(state, defs, roster, company, *cost) {
        return;
    }
    match growth {
        Growth::Takeover(building) => {
            companies::take_over(state, defs, roster, company, *building, *cost);
        }
        Growth::Level(at) => {
            let plan = plans.remove(*at);
            if let Some(place) = plan.work(state, defs, country) {
                companies::start_project(state, defs, company, place, plan.cost);
            }
        }
    }
}

/// New levels of its own places, and new places of its industry: with what the company pays for each,
/// and in how many weeks it gets that back after tax.
fn levels(
    state: &State,
    defs: &Defs,
    roster: &Roster,
    (country, company): (CountryId, CompanyId),
    plans: &[Plan],
) -> Vec<(Growth, f64, f64)> {
    let rates = &state.countries.rates[country];
    let industry = state.companies.industry[company];
    let has_room = has_room(state, defs, country, company);
    let mut options = Vec::new();
    for (at, plan) in plans.iter().enumerate() {
        let Some((node, building_type)) = plan.site() else {
            continue;
        };
        let may = match roster.building_at(state, node, building_type) {
            Some(building) => {
                let site = state.companies.sites.get(&building);
                site.is_some_and(|site| site.company == company)
            }
            None => {
                let holder = companies::chartered(state, defs, country, building_type);
                defs.companies.industry_of(building_type) == industry
                    && has_room
                    && holder.is_none_or(|holder| holder == company)
            }
        };
        if may {
            let cost = plan.cost * (1.0 - rates.subsidy);
            let weeks = plan.weeks_to_pay_back(rates.profit_tax) * (1.0 - rates.subsidy);
            options.push((Growth::Level(at), cost, weeks));
        }
    }
    options
}

/// Independent businesses of its industry in the country that earn something.
fn takeovers(
    state: &State,
    defs: &Defs,
    roster: &Roster,
    (country, company): (CountryId, CompanyId),
) -> Vec<(Growth, f64, f64)> {
    if !has_room(state, defs, country, company) {
        return Vec::new();
    }
    let industry = state.companies.industry[company];
    let kept = 1.0 - state.countries.rates[country].profit_tax;
    let independent = independent(state, defs, roster, country);
    let ours = independent
        .into_iter()
        .filter(|(_, of, _)| Some(*of) == industry);
    let options = ours.map(|(building, _, earning)| {
        let price = companies::asking_price(state, defs, roster, building);
        (Growth::Takeover(building), price, price / (earning * kept))
    });
    options.collect()
}

fn has_room(state: &State, defs: &Defs, country: CountryId, company: CompanyId) -> bool {
    let most = business_terms(defs, state.countries.laws[country]).sites;
    most.is_none_or(|most| state.companies.sites_of(company).count() < most as usize)
}

/// Businesses that local owners run at a profit, by industry, and what they earn in a week.
fn independent(
    state: &State,
    defs: &Defs,
    roster: &Roster,
    country: CountryId,
) -> Vec<(BuildingId, IndustryId, f64)> {
    let nodes = state.nodes.owner.ids();
    let nodes = nodes.filter(|node| state.governor(*node) == Some(country));
    let buildings = nodes.flat_map(|node| &roster.buildings[node]);
    let independent = buildings.filter_map(|building| {
        let kind = state.buildings.building_type[*building];
        let industry = defs.companies.industry_of(kind)?;
        let free = !state.companies.sites.contains_key(building)
            && economy::has_owners(state, defs, roster, state.buildings.node[*building]);
        let earning = companies::earning(state, defs, roster, *building);
        (free && earning > 0.0).then_some((*building, industry, earning))
    });
    independent.collect()
}

/// The owners of the independent business that earns the most make it a company, if there are enough
/// owners in the country for another one, and not too many rivals.
fn found(state: &mut State, defs: &Defs, roster: &Roster, country: CountryId) {
    let rules = &defs.companies.founding;
    let open = open_companies(state, country);
    let owners = economy::owners_of(state, defs, country);
    if (open.len() + 1) as f64 * rules.owners_per_company > owners {
        return;
    }
    let rivals = |industry: IndustryId| {
        let same = open
            .iter()
            .filter(|id| state.companies.industry[**id] == Some(industry));
        same.map(|id| state.companies.home[*id])
            .collect::<Vec<NodeId>>()
    };
    let mut candidates = independent(state, defs, roster, country);
    candidates.retain(|(building, industry, _)| {
        let rivals = rivals(*industry);
        rivals.len() < rules.rivals as usize && !rivals.contains(&state.buildings.node[*building])
    });
    let best = candidates
        .into_iter()
        .max_by(|(_, _, a), (_, _, b)| a.total_cmp(b));
    if let Some((building, ..)) = best {
        companies::found(state, defs, building);
    }
}
