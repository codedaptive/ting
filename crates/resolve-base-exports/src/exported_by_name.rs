//! `exported_by_name`: what a file exports under a name.

use super::exported_nodes::exported_nodes;
use super::local_export_aliases::local_export_aliases;
use super::exported_nodes::module_bindings_first;
use super::exported_nodes::nodes_in_file_named;
use resolve_base_model::context::ResolutionContext;
use ::shared_model::Node;

/// What `file` exports as `name`: the first exported declaration of that name (in a JS-family file, the first own
/// binding), else the declaration a local export clause or CommonJS assignment binds to it (`export { impl as alias }`:
/// the file's nodes named `impl`, exported or not, through `module_bindings_first`, so in a JS-family file a module
/// binding beats a member of that name, and a member answers when no binding has it: `const { g } = d; export { g }`
/// gives `d::g`),
/// so an importer asking for the renamed name reaches the real symbol instead of falling to the name matcher, which
/// cannot cross the rename. The alias scan reads the raw text of any file, comments and Python docstrings
/// included, as the fork's `exportedByName` does (import-resolver.ts:377-395, alias-binding.ts:115 at 4fdda779).
/// In Python an export clause in a docstring binds nothing.
pub fn exported_by_name(file: &str, name: &str, ctx: &dyn ResolutionContext) -> Option<Node> {
    let declared = exported_nodes(file, ctx);
    if let Some(direct) = declared.iter().find(|n| n.name == name) {
        return Some(direct.clone());
    }
    let content = ctx.read_file(file).filter(|c| c.contains("export"))?;
    // The first alias of a name that has a declaration wins; one the file exports directly is not an alias.
    local_export_aliases(&content)
        .into_iter()
        .filter(|(exported, _)| exported == name)
        .find_map(|(_, local)| {
            module_bindings_first(file, nodes_in_file_named(file, &local, ctx))
                .into_iter()
                .next()
        })
}
