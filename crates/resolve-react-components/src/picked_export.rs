//! `picked_export`: the component a loader picks from the module it loads (4fdda779 frameworks/react.ts:500-507).

use std::collections::BTreeSet;

use ::resolve_base::context::ResolutionContext;
use ::resolve_base::project_config::ProjectConfig;

use crate::exported_component_in::exported_component_in;
use crate::lazy_module_file::lazy_module_file;

/// The node id of the export named `name` of the module `spec` loads, through barrels. `reads` collects the files
/// the lookup reads, in order.
pub(crate) fn picked_export(
    spec: &str,
    name: &str,
    from_file: &str,
    ctx: &dyn ResolutionContext,
    cfg: &ProjectConfig,
    reads: &mut Vec<String>,
) -> Option<String> {
    let file = lazy_module_file(spec, from_file, ctx, cfg)?;
    exported_component_in(&file, name, ctx, cfg, &BTreeSet::new(), reads)
}
