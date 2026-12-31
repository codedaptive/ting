use super::{cpp_namespace_aliases_in, is_cpp_alias_file};
use ::resolve_base::context::ResolutionContext;
use std::collections::HashMap;

pub(super) fn cpp_namespace_aliases(ctx: &dyn ResolutionContext) -> HashMap<String, String> {
    let mut aliases = HashMap::new();
    for file in ctx.get_all_files().iter().filter(|f| is_cpp_alias_file(f)) {
        let Some(source) = ctx.read_file(file) else {
            continue;
        };
        for (name, target) in cpp_namespace_aliases_in(&source) {
            aliases.entry(name).or_insert(target);
        }
    }
    aliases
}
