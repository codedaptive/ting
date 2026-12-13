//! `exported_component`: the component a file exports under a name, through barrels (4fdda779
//! frameworks/react.ts:524-604).

use std::collections::BTreeSet;

use ::resolve_base::context::ResolutionContext;
use ::resolve_base::project_config::ProjectConfig;

use crate::exported_component_in::exported_component_in;

/// The node id of the component `file` exports as `name` (`default` for its default export): one it declares —
/// `export default Page`, `export function Component`, `export { Page as Component }`, `export default observer(Login)`
/// — or one it forwards from the module that declares it, as a barrel `index.ts` does. `visited` holds files already
/// passed (none, for a fresh lookup); a lookup gives up past four hops. When given, `reads` gains every file the
/// lookup reads, so a caller can redraw when one changes. Import specifiers resolve through `cfg`, the caller's
/// project config, so the lookups that share it read the project's aliases and workspaces once.
pub fn exported_component(
    file: &str,
    name: &str,
    ctx: &dyn ResolutionContext,
    cfg: &ProjectConfig,
    visited: &BTreeSet<String>,
    reads: Option<&mut BTreeSet<String>>,
) -> Option<String> {
    let mut read = Vec::new();
    let id = exported_component_in(file, name, ctx, cfg, visited, &mut read);
    if let Some(reads) = reads {
        reads.extend(read);
    }
    id
}
