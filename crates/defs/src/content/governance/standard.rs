//! The built-in governance, for definitions that came without one.

use super::{link, GovernanceDef, RawGovernance, Refs, STANDARD};
use crate::content::check::Keys;
use crate::content::{GoodDef, InterestGroupDef, MethodDef, ProfessionDef, TechDef};
use crate::{GoodId, IdVec, IgId, MethodId, ProfessionId, TechId};

impl GovernanceDef {
    /// What refers to goods, professions, methods, techs, or groups that do not exist there is
    /// left out, and so is a law whose tech does not exist.
    pub fn standard(
        goods: &IdVec<GoodId, GoodDef>,
        professions: &IdVec<ProfessionId, ProfessionDef>,
        methods: &IdVec<MethodId, MethodDef>,
        techs: &IdVec<TechId, TechDef>,
        groups: &IdVec<IgId, InterestGroupDef>,
    ) -> Self {
        let valid = "definitions and the built-in governance are valid";
        let refs = Refs {
            goods: &Keys::collect("goods.ron", goods).expect(valid),
            professions: &Keys::collect("professions.ron", professions).expect(valid),
            methods: &Keys::collect("methods.ron", methods).expect(valid),
            techs: &Keys::collect("techs.ron", techs).expect(valid),
            groups: &Keys::collect("interest_groups.ron", groups).expect(valid),
        };
        let mut raw: RawGovernance = ron::Options::default()
            .with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)
            .from_str(STANDARD)
            .expect(valid);

        let known = |tech: &String| refs.techs.has(tech);
        let laws = std::mem::take(&mut raw.laws);
        raw.laws = laws
            .iter()
            .filter(|law| law.unlocked_by.as_ref().is_none_or(known))
            .cloned()
            .collect();
        for law in raw.laws.iter_mut() {
            law.stances.retain(|stance| refs.groups.has(&stance.group));
        }
        raw.politics
            .tariff_interests
            .retain(|interest| refs.groups.has(&interest.group) && refs.goods.has(&interest.good));
        let creditors = &mut raw.politics.creditors;
        creditors.retain(|creditor| refs.groups.has(&creditor.group));
        let administration = &mut raw.administration;
        administration
            .officials
            .retain(|o| refs.professions.has(&o.profession));
        administration.tech_bonuses.retain(|b| known(&b.tech));
        let research = &mut raw.research;
        research.schools.retain(|s| refs.methods.has(&s.method));
        research
            .scholars
            .retain(|s| refs.professions.has(&s.profession));
        let colonization = &mut raw.colonization;
        colonization
            .supplies
            .retain(|item| refs.goods.has(&item.good));
        colonization.tech_bonuses.retain(|b| known(&b.tech));
        link(raw, &refs).expect(valid)
    }
}
