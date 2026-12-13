//! `cpp_overload_parameters`: the parameter list a C++ overload's defaults are read from.

use resolve_cpp_syntax::cpp_parent_scope;
use resolve_cpp_templates::is_cpp_class;
use resolve_call_syntax::split_top_level;
use resolve_cpp_syntax::strip_cpp_template_arguments;
use crate::cpp_macro_method_head::cpp_macro_method_head;
use resolve_call_syntax::cpp_paren_list_after;
use resolve_call_syntax::cpp_paren_list_in;
use crate::cpp_parameter_type::cpp_parameter_type;
use crate::cpp_without_comments::cpp_without_comments;
use crate::non_type_tokens::NON_TYPE_TOKENS;
use resolve_base_model::context::ResolutionContext;
use resolve_base_objects::range_within;
use shared_model::{Node, NodeKind};
use regex::Regex;
use std::sync::LazyLock;

/// The words `normalizeCppTypeName` blanks before it takes a type's last name.
static TYPE_WORDS: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?-u:\b)(?:const|volatile|mutable|typename|class|struct)(?-u:\b)").ok());

/// The last name of the declared C++ type `ty` (`vector` for `const std::vector<int>&`), `None` when it names none:
/// its template arguments close more than they open, or its last name is empty or a non-type word (fork
/// `normalizeCppTypeName` with `cppTypeBeganAbove`, name-matcher.ts:16516-16523 and 16586-16607).
fn normalize_cpp_type_name(ty: &str) -> Option<String> {
    let mut depth = 0isize;
    for c in ty.chars() {
        depth += match c {
            '<' => 1,
            '>' => -1,
            _ => 0,
        };
        if depth < 0 {
            return None;
        }
    }
    let bare = TYPE_WORDS.as_ref()?.replace_all(ty, " ").replace(['&', '*'], " ");
    let normalized = strip_cpp_template_arguments(&bare).split_whitespace().collect::<Vec<_>>().join(" ");
    let last = normalized.rsplit("::").find(|p| !p.is_empty())?;
    (!NON_TYPE_TOKENS.contains(&last)).then(|| last.to_owned())
}

/// Each parameter of the list `list` by its type's last name, or as written when that names no type; `void` dropped.
fn parameter_types(list: &str) -> Vec<String> {
    split_top_level(&cpp_without_comments(list))
        .into_iter()
        .filter(|p| p != "void")
        .map(|p| normalize_cpp_type_name(&cpp_parameter_type(&p)).unwrap_or(p))
        .collect()
}

/// The first list, in `class`'s lines, that declares `name` with a default (a `=`) and the parameter types `want`.
fn declared_with_defaults(class: &Node, name: &str, want: &[String], ctx: &dyn ResolutionContext) -> Option<String> {
    let lines = ctx.read_lines(&class.file_path).unwrap_or_else(|| [].into());
    let word = Regex::new(&format!(r"(?-u:\b){}\s*\(", regex::escape(name))).ok()?;
    let last = (class.end_line as usize).min(lines.len());
    (class.start_line as usize..=last)
        .filter(|&line| line >= 1 && word.is_match(&lines[line - 1]))
        .filter_map(|line| {
            let line = u32::try_from(line).ok()?;
            cpp_paren_list_after(ctx.read_lines(&class.file_path).as_deref(), line, 0, name)
        })
        .find(|list| list.contains('=') && parameter_types(list) == want)
}

/// The parameter list of the C++ overload `n`, its `( … )` without the parentheses, as it gives the parameters'
/// defaults: for a method defined outside its class, the first list a declaration of that class writes for `name` with
/// a default and the same parameter types (protobuf's out-of-line `Printer::Annotate(…, absl::optional<Semantic>
/// semantic)`, whose declaration gave `semantic` its `= absl::nullopt`); else its own list, read after `name` from the
/// node's first line, or from the expanded head a macro-defined method carries. `None` when its own list cannot be
/// read (fork `cppOverloadParameters` and `cppParametersGivingDefaults`, name-matcher.ts:33196-33244).
pub(crate) fn cpp_overload_parameters(n: &Node, name: &str, ctx: &dyn ResolutionContext) -> Option<String> {
    let own = match cpp_macro_method_head(n) {
        Some(head) => cpp_paren_list_in(head, 0, name),
        None => cpp_paren_list_after(ctx.read_lines(&n.file_path).as_deref(), n.start_line, 0, name),
    }?;
    if n.kind != NodeKind::Method {
        return Some(own);
    }
    let classes: Vec<Node> =
        ctx.get_nodes_by_qualified_name(cpp_parent_scope(&n.qualified_name)).into_iter().filter(is_cpp_class).collect();
    if classes.iter().any(|c| c.file_path == n.file_path && range_within(n, c)) {
        return Some(own);
    }
    let want = parameter_types(&own);
    Some(classes.iter().find_map(|class| declared_with_defaults(class, name, &want, ctx)).unwrap_or(own))
}
