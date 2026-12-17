//! `lazy_value_modules`: the modules a file's values load lazily, with the barrels passed (4fdda779
//! frameworks/react.ts:710-726).

use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_config::ProjectConfig;
use ::shared_model::NodeKind;

use resolve_react_bindings::is_pascal_case;
use crate::lazy_route_component::lazy_route_component;
use crate::picked_export::picked_export;
use resolve_react_loaders::value_loader;

/// Every file the component lookups for `file_path`'s lazily loading module-level PascalCase values read: each
/// loaded module and the barrels that forward it, in the order read, once each. A JSX tag naming one of those values
/// is drawn from these files (`declared_component`), so a sync that changes one redraws the tag. Specifiers resolve
/// through `cfg`, the caller's project config.
pub fn lazy_value_modules(
    file_path: &str,
    ctx: &dyn ResolutionContext,
    cfg: &ProjectConfig,
) -> Vec<String> {
    let mut reads = Vec::new();
    for node in ctx.get_nodes_in_file(file_path) {
        let value = matches!(node.kind, NodeKind::Constant | NodeKind::Variable);
        if !value || node.qualified_name != node.name || !is_pascal_case(&node.name) {
            continue;
        }
        let Some(loaded) = value_loader(&node, ctx) else {
            continue;
        };
        if loaded.member == "default" {
            lazy_route_component(&loaded.spec, file_path, ctx, cfg, &mut reads);
        } else {
            picked_export(
                &loaded.spec,
                &loaded.member,
                file_path,
                ctx,
                cfg,
                &mut reads,
            );
        }
    }
    reads
}
