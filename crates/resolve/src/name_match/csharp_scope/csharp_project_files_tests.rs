// codechi:test rit
//! `csharp_project_files`: the fork's disk listing (`name-matcher.ts:8023-8036`, `8089-8100`) needs a project root.

use super::csharp_project_files::csharp_project_files;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;

#[test]
fn csharp_no_project_root_lists_no_project_file() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("App.csproj", "<Project />");
    assert!(csharp_project_files(None, &ctx, &ExactNameMemo::default()).is_empty());
}
