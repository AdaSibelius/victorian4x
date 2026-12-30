//! What companies are called, and what was ordered about them.

use defs::{CompanyId, Corporate, IndustryId, LinkId, Posting, WorldCommand};

use super::names::posting_name;
use super::Facts;

impl<'a> Facts<'a> {
    /// After its home and what it does, or the country it carries freight for.
    pub fn company(self, id: CompanyId) -> String {
        let row = self.snapshot.companies[id];
        match (row.industry, row.country) {
            (Some(industry), _) => {
                let industry = &self.defs.companies.industries[industry];
                format!("{} {}", self.node(row.home), industry.company)
            }
            (None, Some(country)) => format!("Carriers of {}", self.country(country)),
            (None, None) => format!("Carriers at {}", self.node(row.home)),
        }
    }

    pub fn industry(self, id: Option<IndustryId>) -> &'a str {
        id.map_or("Freight", |id| &self.defs.companies.industries[id].name)
    }

    pub fn is_our_company(self, id: CompanyId) -> bool {
        self.player().is_some() && self.snapshot.companies[id].country == self.player()
    }

    /// Those who run a link, if any company does.
    pub fn carriers_of(self, link: LinkId) -> Vec<CompanyId> {
        let mut carriers: Vec<_> = self.snapshot.links[link].carriers.into_iter().collect();
        carriers.dedup();
        carriers.into_iter().flatten().collect()
    }

    /// Whether some company of ours has a charter for an industry, or gets one on the next day.
    pub fn is_chartered(self, industry: IndustryId) -> bool {
        let companies = &self.snapshot.companies;
        let ours =
            |id: CompanyId| companies[id].industry == Some(industry) && self.is_our_company(id);
        let mut holders = companies.ids().filter(|id| companies[*id].has_charter);
        let ordered = |command: &WorldCommand| match command {
            WorldCommand::GrantCharter { company, .. } => ours(*company).then_some(()),
            _ => None,
        };
        holders.any(ours) || self.ordered(ordered).is_some()
    }

    /// Whether a company has a charter, or is one that we could grant it to.
    pub fn may_have_charter(self, id: CompanyId) -> bool {
        let row = self.snapshot.companies[id];
        row.has_charter || row.industry.is_some() && self.is_our_company(id)
    }

    /// What a term of a number about companies is called.
    pub fn corporate(self, cause: Corporate) -> String {
        let name = match cause {
            Corporate::Specialization => "Experience from its other places",
            Corporate::ProfitTax => posting_name(Posting::ProfitTax),
            Corporate::StateDividends => posting_name(Posting::StateDividends),
            Corporate::Subsidies => posting_name(Posting::Subsidies),
            Corporate::CharterFees => posting_name(Posting::CharterFees),
            Corporate::PassedOn => "Passed on by its businesses",
            Corporate::Rescues => "Given to its businesses in need",
            Corporate::SharesSold => "Shares sold",
            Corporate::DividendsPaid => "Dividends paid",
            Corporate::Expansion => "Set aside for building",
            Corporate::Takeovers => "Paid for other businesses",
            Corporate::Fares => "Its part of the usual fares",
            Corporate::Surcharges => "Congestion surcharges",
            Corporate::UpkeepGoods => "Goods for repairs",
            Corporate::Companies => "Cash of companies",
            Corporate::CashAtHand => "Cash at hand",
            Corporate::Worth => "Worth of the company",
            Corporate::EquipmentValue => "Equipment of its businesses",
            Corporate::MarketShare => "Its share of the market",
            Corporate::FreeShare => "Share that leaves prices alone",
            Corporate::Repair => "State of repair",
            Corporate::LackOf(good) => return format!("Lack of {}", self.good(good)),
        };
        name.to_owned()
    }
}
