//! Buildings as they stand when a campaign starts or a new one opens.

use defs::{BuildingId, BuildingTypeId, Defs, MethodId, NodeId};

use super::start::{base_prices, no_goods};
use super::Buildings;
use crate::economy;

impl Buildings {
    /// A building that has been running for a while: equipped, supplied, and solvent.
    pub(crate) fn add_running(
        &mut self,
        defs: &Defs,
        node: NodeId,
        building_type: BuildingTypeId,
        method: MethodId,
        level: u32,
    ) {
        let id = self.add_empty(defs, node, building_type, method, level);
        let (def, levels) = (&defs.methods[method], f64::from(level));
        let throughput = economy::throughput(defs, level);
        for input in &def.inputs {
            self.inputs[id][input.good] =
                input.amount * levels * throughput * defs.economy.industry.input_weeks;
        }
        for item in &def.equipment {
            self.equipment[id][item.good] = item.amount * levels;
        }
        if !def.outputs.is_empty() {
            let wage = |profession| economy::reference_wage(defs, profession);
            let weekly = economy::running_cost(defs, method, &base_prices(defs), wage);
            self.cash[id] = weekly * levels * defs.economy.industry.working_capital_weeks;
        }
    }

    /// What sellers keep beyond a week's sales (ADR-088) lies in every store, so that people find
    /// something to buy on the first market day (ADR-091). Saves of version 1 stay without it.
    pub(super) fn fill_stores(&mut self, defs: &Defs) {
        let weeks = (defs.economy.freight.stock_weeks - 1.0).max(0.0);
        for id in self.node.ids() {
            let level = self.level[id];
            let levels = f64::from(level) * economy::throughput(defs, level);
            for output in &defs.methods[self.method[id]].outputs {
                self.outputs[id][output.good] = output.amount * levels * weeks;
            }
        }
    }

    /// A building with no money, goods, or equipment.
    pub(crate) fn add_empty(
        &mut self,
        defs: &Defs,
        node: NodeId,
        building_type: BuildingTypeId,
        method: MethodId,
        level: u32,
    ) -> BuildingId {
        self.node.push(node);
        self.building_type.push(building_type);
        self.method.push(method);
        self.level.push(level);
        self.cash.push(0.0);
        self.inputs.push(no_goods(defs));
        self.outputs.push(no_goods(defs));
        self.equipment.push(no_goods(defs));
        self.buffer.push(no_goods(defs));
        self.pending.push(None);
        self.last_run.push(None)
    }
}
