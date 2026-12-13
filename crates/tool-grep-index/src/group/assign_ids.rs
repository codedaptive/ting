use crate::result::GrepGroup;
use std::collections::HashMap;

/// Port of grep-core.ts `assignIds`: suffix duplicate display ids in final output order.
pub fn assign_ids(groups: &mut [GrepGroup]) {
    let mut seen = HashMap::new();
    for group in groups {
        let Some(symbol) = &mut group.symbol else {
            continue;
        };
        let count = seen.entry(symbol.id.clone()).or_insert(0);
        *count += 1;
        if *count > 1 {
            symbol.id = format!("{}~{count}", symbol.id);
        }
    }
}
