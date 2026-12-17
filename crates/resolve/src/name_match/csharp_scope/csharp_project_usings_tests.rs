// codechi:test rit
//! Fork `csharpProjectUsings` (`name-matcher.ts:8081-8116`). Project files come from a disk listing under the project
//! root, which a unit test does not make: with no root there is no project and no project using.

use super::csharp_project_usings::csharp_project_usings;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;

#[test]
fn csharp_no_project_root_means_no_project() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/App.csproj", "<Project><ItemGroup><Using Include=\"App.Core\" /></ItemGroup></Project>");
    ctx.add_file("src/Usings.cs", "global using App.Support;\n");
    let found = csharp_project_usings(Some("src"), &ctx, &ExactNameMemo::default());
    assert!(found.0.is_empty());
    assert!(!found.1);
}
