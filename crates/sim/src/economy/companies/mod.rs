//! Companies: private owners who pool several businesses of one industry, or carry freight for a
//! country. A company lives from what its businesses pass on, comes to their aid, builds or buys
//! more of them, and pays out the rest by share.

mod carriers;
mod charters;
mod figures;
mod holdings;
mod projects;
mod shares;
mod sites;

pub(super) use carriers::{collect_fares, repair};
pub(crate) use carriers::{
    explain_link_condition, explain_link_earnings, is_carried, runs, supplies,
};
pub(crate) use charters::{
    chartered, explain_fee as explain_charter_fee, grant, in_force, last_granted,
};
pub(crate) use figures::{explain_cash, explain_profit, explain_profit_tax, explain_sites};
pub(crate) use holdings::Holdings;
pub(crate) use projects::{can_raise, pay_for, start as start_project};
pub(super) use projects::{finish_building, finish_link, give_back};
pub(crate) use shares::explain_worth;
pub(super) use shares::{pay_out, sell, support};
pub(crate) use sites::{asking_price, earning, found, take_over};
pub(super) use sites::{close_week, open_week, record_earnings, skill};
