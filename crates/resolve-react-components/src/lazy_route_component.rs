//! `lazy_route_component`: the component a lazily loaded module renders (4fdda779 frameworks/react.ts:485-491).

use std::collections::BTreeSet;

use ::resolve_base::context::ResolutionContext;
use ::resolve_base::project_config::ProjectConfig;

use crate::exported_component_in::exported_component_in;
use crate::lazy_module_file::lazy_module_file;

/// The node id of the module's default export, else of its `Component` export, through barrels. `reads` collects
/// the files the lookups read, in order.
pub(crate) fn lazy_route_component(
    spec: &str,
    from_file: &str,
    ctx: &dyn ResolutionContext,
    cfg: &ProjectConfig,
    reads: &mut Vec<String>,
) -> Option<String> {
    let file = lazy_module_file(spec, from_file, ctx, cfg)?;
    exported_component_in(&file, "default", ctx, cfg, &BTreeSet::new(), reads)
        .or_else(|| exported_component_in(&file, "Component", ctx, cfg, &BTreeSet::new(), reads))
}
