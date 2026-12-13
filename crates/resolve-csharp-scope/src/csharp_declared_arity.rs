//! `csharp_declared_arity`: how many type parameters a C# type declares.

use std::sync::LazyLock;

use crate::csharp_declaration_source::csharp_declaration_source;
use crate::remember::remember;
use resolve_name_memo::ExactNameMemo;
use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;
use shared_model::NodeKind;
use regex::Regex;

// Fork `name-matcher.ts:8207`: a Razor component's `@typeparam` line, U+FEFF counted as space as JavaScript's `\s`
// counts a byte-order mark. A compile error counts none.
static TYPEPARAM: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"^[\s\x{FEFF}]*@typeparam(?-u:\b)"));

/// The type parameters the first `class|struct|interface|record|enum Name<…>` in `source` lists (fork
/// `name-matcher.ts:8211-8213`): a later one is in a comment or a string.
fn listed_arity(source: &str, name: &str) -> usize {
    let pattern = format!(
        r"(?-u:\b)(?:class|struct|interface|record|enum)\s+(?:(?:class|struct)\s+)?{}(?-u:\b)(?:\s*<([^<>]*)>)?",
        regex::escape(name)
    );
    let Some(declaration) = cached_regex(&pattern) else {
        return 0;
    };
    let params = declaration.captures(source).and_then(|c| c.get(1));
    params.map_or(0, |params| params.as_str().split(',').count())
}

/// Fork `csharpDeclaredArity` (`name-matcher.ts:8200-8216`): how many type parameters `ty` declares, `class Cache<K,
/// V>` 2, `class List` 0; for a Razor component, its file's `@typeparam` lines. Files are read through `memo`; the
/// answer is kept there per node id.
pub(crate) fn csharp_declared_arity(ty: &Node, ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> usize {
    remember(&memo.csharp.type_arity, ty.id.clone(), || {
        if ty.kind != NodeKind::Component {
            return listed_arity(&csharp_declaration_source(ty, ctx, memo), &ty.name);
        }
        let (Some(file), Ok(typeparam)) = (memo.file(ctx, &ty.file_path), &*TYPEPARAM) else {
            return 0;
        };
        file.lines.iter().filter(|line| typeparam.is_match(line)).count()
    })
}
