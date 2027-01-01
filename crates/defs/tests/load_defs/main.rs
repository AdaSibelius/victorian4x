//! Loading a data directory through `load_defs`.

mod ai;
mod budget;
mod companies;
mod diplomacy;
mod earth;
mod files;
mod fixture;
mod governance;
mod livelihoods;
mod military;
mod references;
mod repeats;
mod start_forces;
mod starting_budgets;
mod starting_debts;
mod tech_tree;
mod terms_of_work;
mod values;

use defs::{
    load_defs, BuildingTypeId, Control, CountryId, Date, GoodId, IgId, MethodId, NodeId,
    ProfessionId, TechId,
};

use fixture::valid_dir;

#[test]
fn keys_become_ids_numbered_in_file_order() {
    let defs = load_defs(&valid_dir()).expect("the fixture is valid");
    let (puddling, coal, laborers) = (TechId(1), GoodId(1), ProfessionId(0));

    assert_eq!(defs.goods[coal].key, "coal");
    let smelting = &defs.methods[MethodId(1)];
    assert_eq!(smelting.inputs[0].good, coal);
    assert_eq!(smelting.unlocked_by, Some(puddling));
    assert_eq!(defs.methods[MethodId(0)].unlocked_by, None);
    assert_eq!(defs.techs[TechId(0)].requires, [puddling]);
    assert_eq!(
        defs.interest_groups[IgId(0)].support[0].profession,
        laborers
    );

    let scenario = &defs.scenario;
    assert_eq!(scenario.start, Date::CAMPAIGN_START);
    assert_eq!(scenario.countries[CountryId(1)].capital, NodeId(2));
    assert_eq!(
        scenario.nodes[NodeId(1)].control,
        Control::Country(CountryId(0))
    );
    assert_eq!(scenario.nodes[NodeId(3)].control, Control::Frontier);
    assert_eq!(scenario.buildings[1].building, BuildingTypeId(1));
    assert_eq!(scenario.pops[3].node, NodeId(3));
}
