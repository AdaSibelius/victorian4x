//! Companies in saves, and what campaigns from before them gain.

use std::sync::Arc;

use defs::{
    Amount, BuildingId, BuildingTypeId, CarriedMode, CompanyId, Defs, GoodId, IndustryId, LinkId,
    LinkModeId, MethodId, NodeId, Posting, ProfessionId, Rate, StartBuilding, StartPop,
    WorldCommand,
};
use sim::World;

use crate::campaign::FRANCE;
use crate::common::{fixture_defs, run, BRITAIN};

/// `incorporated_campaign()`, written when saves were at version 12. Never regenerate it.
const SAVE_V12: &[u8] = include_bytes!("../fixtures/save_v12.bin");
const SAVE_V11: &[u8] = include_bytes!("../fixtures/save_v11.bin");

const LONDON: NodeId = NodeId(0);
const WIGAN: NodeId = NodeId(1);
const COAL: GoodId = GoodId(1);
const IRON: GoodId = GoodId(2);
const LABORERS: ProfessionId = ProfessionId(0);
const CLERKS: ProfessionId = ProfessionId(1);
const LANE: LinkId = LinkId(1);
const CARRIER: CompanyId = CompanyId(0);
const MINERS: CompanyId = CompanyId(2);
const MINING: IndustryId = IndustryId(0);

/// Two mines whose owners will make them a company, while carriers look for iron that nobody makes.
pub fn incorporated_defs() -> Defs {
    let mut defs = (*fixture_defs()).clone();
    defs.companies.founding.rivals = 1;
    defs.companies.growth.premium_weeks = 1.0;
    defs.livelihoods.owners.investment_share = 0.9;
    let some = |good, amount| vec![Amount { good, amount }];
    defs.professions[LABORERS].basic_needs = some(COAL, 8.0);
    defs.professions[CLERKS].basic_needs = some(COAL, 8.0);
    for mode in [LinkModeId(0), LinkModeId(1)] {
        defs.companies.carriers.modes.push(CarriedMode {
            mode,
            supplies: some(IRON, 50.0),
            widened_with: None,
        });
    }
    // Wigan has coal to spare, and London is close enough to want it.
    defs.scenario.pops[1].size = 12_000;
    defs.link_modes[LinkModeId(0)].cost_per_ton_km = 0.0001;
    defs.scenario.buildings.truncate(1);
    defs.scenario.buildings.push(StartBuilding {
        node: LONDON,
        building: BuildingTypeId(0),
        method: MethodId(0),
        level: 1,
    });
    for (node, profession, size) in [(WIGAN, CLERKS, 1000), (LONDON, LABORERS, 2000)] {
        defs.scenario.pops.push(StartPop {
            node,
            profession,
            size,
            enslaved: false,
        });
    }
    defs
}

/// Six months in which that company buys or builds, pays a tax on its profits, and has a charter.
pub fn incorporated_campaign() -> World {
    let mut world = World::new(Arc::new(incorporated_defs()), 42);
    run(&mut world, 61);
    let country = BRITAIN;
    let company = MINERS;
    let tax = WorldCommand::SetRate {
        country,
        rate: Rate::ProfitTax,
        thousandths: 100,
    };
    for order in [tax, WorldCommand::GrantCharter { country, company }] {
        assert_eq!(world.submit(order), Ok(()));
    }
    run(&mut world, 121);
    world
}

#[test]
fn a_version_12_save_loads_with_its_companies_their_links_and_their_charter() {
    let mut world = World::load(SAVE_V12).expect("version 12 saves stay readable");
    let state = world.state();
    assert_eq!((state.days_elapsed, state.seed), (182, 42));
    let companies = &state.companies;
    assert_eq!(companies.industry[MINERS], Some(MINING));
    let mines: Vec<_> = companies.sites_of(MINERS).collect();
    assert_eq!(mines, [BuildingId(0), BuildingId(1)]);
    assert!(mines.iter().all(|mine| companies.skill_of(*mine) > 0.0));
    let charter = companies.charters[&(BRITAIN, MINING)];
    // Granted on day 62, for ten years.
    assert_eq!((charter.company, charter.until), (MINERS, 62 + 3650));
    assert_eq!(state.countries.rates[BRITAIN].profit_tax, 0.1);
    assert!(companies.supplies[&(CARRIER, IRON)].got < 1.0);
    assert!(companies.haulage.iter().any(|haulage| haulage.fares > 0.0));

    let cash = companies.cash[MINERS];
    assert!((world.explain_company_cash(MINERS, None) - cash).abs() < 0.01);
    let mut taxed = 0.0;
    for _ in 0..8 {
        run(&mut world, 7);
        taxed += world.explain_posting(BRITAIN, Posting::ProfitTax, None);
    }
    assert!(taxed > 0.0);
}

#[test]
fn a_version_11_save_gets_carriers_but_no_companies_and_no_tax_on_profits() {
    let mut world = World::load(SAVE_V11).expect("version 11 saves stay readable");
    let state = world.state();
    let companies = &state.companies;
    assert_eq!(companies.home.len(), 2, "one carrier for each country");
    assert_eq!(world.carriers(LANE), [Some(CARRIER), Some(CompanyId(1))]);
    assert!(companies.sites.is_empty() && companies.charters.is_empty());
    assert!(companies.cash.iter().all(|cash| *cash == 0.0));
    let partnerships = |country| {
        let law = state.countries.laws[country].business;
        &world.defs().governance.laws[law].key
    };
    for country in [BRITAIN, FRANCE] {
        assert_eq!(partnerships(country), "partnerships");
        assert_eq!(state.countries.rates[country].profit_tax, 0.0);
        assert_eq!(state.countries.rates[country].subsidy, 0.0);
    }
    // France sets its own rates, but not one that its campaign never knew.
    assert!(state.countries.automated[FRANCE]);
    run(&mut world, 400);
    assert_eq!(world.state().countries.rates[FRANCE].profit_tax, 0.0);
}
