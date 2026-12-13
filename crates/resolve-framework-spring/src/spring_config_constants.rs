//! The config-key nodes Spring binding resolves against (the stand-in for fork 4fdda779
//! src/resolution/frameworks/java.ts:78,113 `context.getNodesByKind('constant')`).

use ::resolve_base_model::context::ResolutionContext;
use ::shared_model::{Language, Node, NodeKind};

/// Config-file extensions whose nodes are read; compared without case, as `is_spring_config_file` accepts.
const CONFIG_EXTENSIONS: &[&str] = &[".yml", ".yaml", ".properties"];

/// The `Constant` nodes in `Yaml` or `Properties` of the indexed files ending `.yml`, `.yaml` or `.properties`, file
/// by file in file order. `ResolutionContext` has no by-kind lookup, and only config files hold such nodes. The fork
/// reads every constant in its store's order, so where two candidates tie, which one is first can differ from it.
pub(crate) fn spring_config_constants(ctx: &dyn ResolutionContext) -> Vec<Node> {
    ctx.get_all_files()
        .iter()
        .filter(|file| {
            let lower = file.to_ascii_lowercase();
            CONFIG_EXTENSIONS.iter().any(|ext| lower.ends_with(ext))
        })
        .flat_map(|file| ctx.get_nodes_in_file(file))
        .filter(|node| node.kind == NodeKind::Constant && matches!(node.language, Language::Yaml | Language::Properties))
        .collect()
}
