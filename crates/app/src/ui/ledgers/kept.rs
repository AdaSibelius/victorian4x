//! What takes a ledger too long to work out in every frame.

use std::sync::Arc;

use crate::facts::{Facts, Stamp};

/// Worked out once for each snapshot and `key`, and then kept under `id`. On small maps, worked
/// out every time.
pub fn once<K, T>(
    ui: &egui::Ui,
    facts: Facts<'_>,
    id: egui::Id,
    key: K,
    work_out: impl FnOnce() -> T,
) -> Arc<T>
where
    K: Clone + PartialEq + Send + Sync + 'static,
    T: Send + Sync + 'static,
{
    let Some(stamp) = facts.stamp() else {
        return Arc::new(work_out());
    };
    let known: Option<(Stamp, K, Arc<T>)> = ui.data(|data| data.get_temp(id));
    if let Some((_, _, found)) = known.filter(|(of, by, _)| *of == stamp && *by == key) {
        return found;
    }
    let found = Arc::new(work_out());
    ui.data_mut(|data| data.insert_temp(id, (stamp, key, Arc::clone(&found))));
    found
}
