//! `java_supertypes_of`: the simple names a Java type's declarations extend or implement.

use crate::is_java_type_kind::is_java_type_kind;
use resolve_base_model::context::file_lines;
use resolve_base_model::context::ResolutionContext;
use shared_model::Language;
use regex::Regex;
use std::sync::LazyLock;

// Fork `name-matcher.ts:5035-5037`; JavaScript's ASCII `\b` and `\w` are written as such (Rust's are Unicode). A
// compile error in any of them finds no supertype.
static CLAUSE: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"(?-u:\b)(?:extends|implements)(?-u:\b)([^{]*)\{"));
static GENERICS: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"<[^<>]*(?:<[^<>]*>[^<>]*)*>"));
static DOTTED_NAME: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"[A-Za-z_$][A-Za-z0-9_$]*(?:\.[A-Za-z_$][A-Za-z0-9_$]*)*"));

/// The names in the `extends`/`implements … {` clause of `head`: generics removed, each dotted name's last segment,
/// the words `extends` and `implements` skipped (fork `name-matcher.ts:5034-5040`).
fn clause_names(head: &str) -> Vec<String> {
    let (Ok(clause), Ok(generics), Ok(dotted_name)) = (&*CLAUSE, &*GENERICS, &*DOTTED_NAME) else {
        return Vec::new();
    };
    let clause = clause.captures(head).and_then(|c| c.get(1)).map_or("", |m| m.as_str());
    let flat = generics.replace_all(clause, "");
    dotted_name
        .find_iter(&flat)
        .filter_map(|m| m.as_str().rsplit('.').next())
        .filter(|simple| !matches!(*simple, "extends" | "implements"))
        .map(str::to_owned)
        .collect()
}

/// The supertype names of every Java type declaration named `type_name`, in declaration order (fork
/// `javaSupertypesOf`, `name-matcher.ts:5021-5043`): each declaration's clause is read from the six lines starting at
/// its `start_line`, joined by spaces, so a header wrapped over several lines still counts.
pub(crate) fn java_supertypes_of(type_name: &str, ctx: &dyn ResolutionContext) -> Vec<String> {
    ctx.get_nodes_by_name(type_name)
        .into_iter()
        .filter(|decl| decl.language == Language::Java && is_java_type_kind(decl.kind))
        .flat_map(|decl| {
            let skip = usize::try_from(decl.start_line.saturating_sub(1)).unwrap_or(usize::MAX);
            let lines = file_lines(ctx, &decl.file_path).unwrap_or_default();
            clause_names(&lines.iter().skip(skip).take(6).map(String::as_str).collect::<Vec<_>>().join(" "))
        })
        .collect()
}
