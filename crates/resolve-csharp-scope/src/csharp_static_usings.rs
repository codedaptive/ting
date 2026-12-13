//! `csharp_static_usings`: the types a C# file sees through static usings.

use std::collections::HashSet;
use std::sync::{Arc, LazyLock};

use crate::csharp_parent_dir::csharp_parent_dir;
use crate::csharp_project_file_usings::csharp_project_file_usings;
use crate::csharp_project_files::csharp_project_files;
use crate::remember::remember;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use regex::Regex;

// Fork `name-matcher.ts:8001`, `8018`, JavaScript's ASCII `\w` written out, and its `\s` at a line start with U+FEFF
// added (JavaScript's `\s` matches a byte-order mark, Rust's does not). A compile error finds no owner.
static FILE_USING: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"(?m)^[\s\x{FEFF}]*(?:global\s+)?using\s+static\s+([A-Za-z0-9_.]+)\s*;"));
static GLOBAL_USING: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"(?m)^[\s\x{FEFF}]*global\s+using\s+static\s+([A-Za-z0-9_.]+)\s*;"));

fn last_segment(dotted: &str) -> String {
    dotted.rsplit('.').next().unwrap_or_default().to_owned()
}

/// The last segment of each dotted name `pattern` captures in `text`, added to `owners`.
fn add_owners(owners: &mut HashSet<String>, pattern: &LazyLock<Result<Regex, regex::Error>>, text: &str) {
    let Ok(pattern) = &**pattern else {
        return;
    };
    owners.extend(pattern.captures_iter(text).filter_map(|c| c.get(1)).map(|m| last_segment(m.as_str())));
}

/// Fork `csharpProjectStaticUsings` (`name-matcher.ts:8007-8041`): the static usings every file under `dir` sees
/// (`None`: the root): the project files' `<Using Include="A.B.Type" Static="true"/>` there and above, and, at the
/// root, every `.cs` file's `global using static`. Kept in `memo` under `dir:<dir>`.
fn project_static_usings(dir: Option<&str>, ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> Arc<HashSet<String>> {
    remember(&memo.csharp.static_usings, format!("dir:{}", dir.unwrap_or(".")), || {
        let mut owners = match dir {
            Some(dir) => (*project_static_usings(csharp_parent_dir(dir), ctx, memo)).clone(),
            None => {
                let mut owners = HashSet::new();
                for file in ctx.get_all_files().iter().filter(|f| f.ends_with(".cs")) {
                    let text = memo.file(ctx, file);
                    let text = text.as_deref().map_or("", |f| f.text.as_str());
                    if text.contains("global using static") {
                        add_owners(&mut owners, &GLOBAL_USING, text);
                    }
                }
                owners
            }
        };
        for (_, text) in csharp_project_files(dir, ctx, memo) {
            owners.extend(csharp_project_file_usings(&text.text, true).iter().map(|name| last_segment(name)));
        }
        Arc::new(owners)
    })
}

/// Fork `csharpStaticUsings` (`name-matcher.ts:7995-8004`): the simple names of the types `file` sees through static
/// usings: its own `using static A.B.Type;`, every file's `global using static`, and the `<Using … Static="true"/>` of
/// the `.csproj` / `.props` files above it. Files are read through `memo`; the answer is kept there per file.
pub(crate) fn csharp_static_usings(
    file: &str,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> Arc<HashSet<String>> {
    remember(&memo.csharp.static_usings, file.to_owned(), || {
        let mut owners = (*project_static_usings(csharp_parent_dir(file), ctx, memo)).clone();
        add_owners(&mut owners, &FILE_USING, memo.file(ctx, file).as_deref().map_or("", |f| f.text.as_str()));
        Arc::new(owners)
    })
}
