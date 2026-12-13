//! `csharp_project_usings`: the namespaces a C# project imports into every file under a directory.

use std::collections::HashSet;
use std::sync::Arc;

use crate::csharp_global_usings::csharp_global_usings;
use crate::csharp_parent_dir::csharp_parent_dir;
use crate::csharp_project_file_usings::csharp_project_file_usings;
use crate::csharp_project_files::csharp_project_files;
use crate::remember::remember;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;

/// Fork `csharpProjectUsings` (`name-matcher.ts:8081-8116`): the `<Using Include="X" />` of the project files from
/// `dir` (`None`: the root) up, with the SDK's implicit usings where a project turns them on, and the `global using X;`
/// of the files under the nearest directory holding a `.csproj` (a global using is its project's alone). The flag says
/// whether a `.csproj` sits at `dir` or above it. Kept in `memo` per directory.
pub(crate) fn csharp_project_usings(
    dir: Option<&str>,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> Arc<(HashSet<String>, bool)> {
    remember(&memo.csharp.project_usings, dir.unwrap_or(".").to_owned(), || {
        let (mut usings, mut project) = match dir {
            Some(dir) => (*csharp_project_usings(csharp_parent_dir(dir), ctx, memo)).clone(),
            None => (HashSet::new(), false),
        };
        for (name, text) in csharp_project_files(dir, ctx, memo) {
            if !project && name.to_ascii_lowercase().ends_with(".csproj") {
                project = true;
                usings.extend(csharp_global_usings(dir, ctx, memo).iter().cloned());
            }
            usings.extend(csharp_project_file_usings(&text.text, false));
        }
        Arc::new((usings, project))
    })
}
