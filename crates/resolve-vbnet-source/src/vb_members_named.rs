//! `vb_members_named`: the members of one name declared directly in a VB.NET type.

use resolve_base_model::context::ResolutionContext;
use shared_model::{Language, Node};

use crate::vb_nodes_by_qualified_name::vb_nodes_by_qualified_name;
use crate::vb_project_of::vb_project_of;

/// The members named `name`, case aside, declared directly in `owner` or in another part of it (fork `membersNamed`,
/// vbnet-receivers.ts:463-491). The parts are VB.NET nodes of `owner`'s name whose qualified name is `owner`'s, case
/// aside, in `owner`'s project (two files in no project count as one project); the members are those parts' files'
/// nodes of qualified name `<owner>::<name>`, case aside, `owner`'s file first, then each part's file in index order.
pub fn vb_members_named(owner: &Node, name: &str, ctx: &dyn ResolutionContext) -> Vec<Node> {
    let project = vb_project_of(&owner.file_path, ctx);
    let own = owner.qualified_name.to_lowercase();
    let mut files = vec![owner.file_path.clone()];
    for part in ctx.shared_nodes_by_lower_name(&owner.name.to_lowercase()).iter() {
        if part.language == Language::Vbnet
            && part.qualified_name.to_lowercase() == own
            && !files.contains(&part.file_path)
            && vb_project_of(&part.file_path, ctx) == project
        {
            files.push(part.file_path.clone());
        }
    }
    let qn = format!("{}::{name}", owner.qualified_name).to_lowercase();
    files
        .iter()
        .flat_map(|file| vb_nodes_by_qualified_name(file, ctx).remove(&qn).unwrap_or_default())
        .collect()
}
