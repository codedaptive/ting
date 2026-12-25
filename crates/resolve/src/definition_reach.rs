use std::collections::{HashMap, HashSet};

use crate::alias_reach::add_aliases;
use crate::import_language::import_language;
use crate::rust::rust_outside_bodies_changed;
use crate::wildcard_reach_names::wildcard_reach_names;
use crate::{definition_delta, DefinitionChange, DefinitionReach};
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::shared::Language;
use ::store::reference_tail::{import_path_keys, module_reference_keys};

pub fn definition_reach(ctx: &dyn ResolutionContext, changes: &[DefinitionChange]) -> DefinitionReach {
    let mut reach = DefinitionReach::default();
    let resolver = JsImportResolver::new();
    let delta = definition_delta(changes);
    let mut paths: HashMap<String, HashSet<String>> = HashMap::new();
    let mut frontier = HashSet::new();
    let mut import_keys = HashSet::new();
    for change in changes {
        if change.before.is_empty() != change.after.is_empty() {
            import_keys.extend(import_path_keys(&change.path));
            reach.parked_keys.extend(module_reference_keys(&change.path));
        }
        for node in change.after.iter().filter(|node| delta.contains(&node.name)) {
            paths.entry(node.name.clone()).or_default().insert(change.path.clone());
            frontier.insert(change.path.clone());
        }
        let Some(language) = import_language(ctx, &change.path) else {
            continue;
        };
        if language == Language::Rust {
            let current = if change.after.is_empty() { None } else { ctx.read_file(&change.path) };
            if rust_outside_bodies_changed(change, current.as_deref().unwrap_or_default()) {
                reach.unknown.insert(Language::Rust);
            }
            continue;
        }
        let Some(before) = old_text(change) else {
            reach.unknown.insert(language);
            continue;
        };
        for (name, file) in wildcard_reach_names(ctx, &resolver, change, language, before) {
            reach.target_names.insert(name.clone());
            reach.parked_keys.insert(name.clone());
            paths.entry(name).or_default().insert(file);
            frontier.insert(change.path.clone());
        }
    }
    add_aliases(
        ctx, &resolver, &paths, frontier, &import_keys, &mut reach.parked_keys,
    );
    reach.parked_keys.extend(import_keys);
    reach
}

fn old_text(change: &DefinitionChange) -> Option<&str> {
    if change.before.is_empty() { Some("") } else { change.before_text.as_deref() }
}
