//! `group_by_module`: the dependents grouped into directory modules, test-only modules apart.

use super::is_test_only::is_test_only;
use super::{dir_label, hub_label, Impacted, Module};
use shared::locale_compare;
use std::cmp::Ordering;
use std::collections::{BTreeSet, HashMap, HashSet};
use tool_support::queries_shared::ChangedFile;

/// The fork's `groupByModule` (blast.ts:518-555): `impacted` grouped into directory modules, returned as the
/// modules and the test-only modules. `origins` carries, per dependent id, the changed files whose walk reached
/// it, so a module's `from` is the real arrow set.
///
/// A dependent inside a file the diff changes is the diff, not reach: it stays in `impacted` and is kept out of
/// the modules. Within a module the symbols are ordered by depth, then path, and the shallowest names the
/// module. Test-only modules are split out, not sorted last: on a repo with a test per module they are most of
/// the dependents and would crowd out the rest. Both lists are ordered by size, then label.
pub(crate) fn group_by_module(
    impacted: &[Impacted],
    changed: &[ChangedFile],
    origins: &HashMap<String, Vec<String>>,
) -> (Vec<Module>, Vec<Module>) {
    let changed_paths: HashSet<&str> = changed.iter().map(|c| c.path.as_str()).collect();
    let mut modules: Vec<Module> = Vec::new();
    let mut by_key: HashMap<String, usize> = HashMap::new();
    for hit in impacted
        .iter()
        .filter(|h| !changed_paths.contains(h.node.path.as_str()))
    {
        let key = dir_label(&hit.node.path);
        let at = *by_key.entry(key.clone()).or_insert_with(|| {
            modules.push(Module {
                label: key.clone(),
                key,
                files: Vec::new(),
                symbols: Vec::new(),
                from: Vec::new(),
            });
            modules.len() - 1
        });
        let module = &mut modules[at];
        module.symbols.push(hit.clone());
        if !module.files.contains(&hit.node.path) {
            module.files.push(hit.node.path.clone());
        }
    }
    for module in &mut modules {
        let from: BTreeSet<&String> = module
            .symbols
            .iter()
            .flat_map(|s| origins.get(&s.node.id).into_iter().flatten())
            .collect();
        module.from = from.into_iter().cloned().collect();
        module.files.sort();
        module.symbols.sort_by(|a, b| {
            a.depth
                .cmp(&b.depth)
                .then_with(|| locale_compare(&a.node.path, &b.node.path))
        });
        let names: Vec<String> = module.symbols.iter().map(|s| s.node.name.clone()).collect();
        module.label = hub_label(&names, &module.key);
    }
    let (mut tests, mut rest): (Vec<Module>, Vec<Module>) =
        modules.into_iter().partition(is_test_only);
    rest.sort_by(by_size);
    tests.sort_by(by_size);
    (rest, tests)
}

/// More symbols first, then label.
fn by_size(a: &Module, b: &Module) -> Ordering {
    b.symbols
        .len()
        .cmp(&a.symbols.len())
        .then_with(|| locale_compare(&a.label, &b.label))
}
