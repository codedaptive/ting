//! `go_alias_target`: the project type a Go alias names.

use std::sync::LazyLock;

use regex::Regex;
use resolve_base_model::context::ResolutionContext;
use shared_model::{Node, NodeKind};

use resolve_go_packages::go_import_package_dir;
use resolve_go_memo::GoMemo;
use crate::go_decl_lines::go_decl_lines;
use crate::is_go_builtin_field_type::is_go_builtin_field_type;
use resolve_go_memo::GoTypeRef;

/// `Name =` or `Name[T any] =`: a defined type has no `=` there.
static HEAD: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^\s*[A-Za-z_][A-Za-z0-9_]*\s*(?:\[[^\]]*\])?\s*=").ok());

/// `T`, `*T`, `pkg.T`, each perhaps with type arguments.
static TARGET: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^\s*(?:\*\s*)?([A-Za-z_][A-Za-z0-9_]*)(?:\s*\.\s*([A-Za-z_][A-Za-z0-9_]*))?\s*(?:\[.*\])?\s*;?\s*$")
        .ok()
});

/// The type a Go alias names, with the directory of the package that declares it: `mvccpb.Event` for
/// `type Event = mvccpb.Event`, `Local` for `type Ptr = *Local`, `List` for `type Items[T any] = List[T]`, read from
/// the declaration's text from the alias's name to the end of its type (fork `goAliasTarget`,
/// `src/resolution/name-matcher.ts:25945-25981`). `Some(None)` for an alias of anything else: a type from outside
/// the project's packages, a predeclared one, a `func(…)` or `map[…]…`. `None` when the node is no alias: a struct,
/// an interface, or a defined type (`type Dur int`), which declares a type of its own. Kept per node id in `go`.
pub fn go_alias_target(node: &Node, ctx: &dyn ResolutionContext, go: &GoMemo) -> Option<Option<GoTypeRef>> {
    if node.kind != NodeKind::TypeAlias {
        return None;
    }
    if let Some(hit) = go.alias_targets.borrow().get(&node.id) {
        return hit.clone();
    }
    let target = read_target(node, ctx, go);
    go.alias_targets.borrow_mut().insert(node.id.clone(), target.clone());
    target
}

/// `go_alias_target`'s answer, read from the alias's declaration.
fn read_target(node: &Node, ctx: &dyn ResolutionContext, go: &GoMemo) -> Option<Option<GoTypeRef>> {
    let (head_re, target_re) = (HEAD.as_ref()?, TARGET.as_ref()?);
    let decl = go_decl_lines(node, go.packages.lines(ctx, &node.file_path).as_deref(), true).join(" ");
    let head = head_re.find(&decl)?;
    let Some(m) = target_re.captures(&decl[head.end()..]) else {
        return Some(None);
    };
    let first = &m[1];
    let (name, dir) = match m.get(2) {
        Some(second) => {
            (second.as_str(), go_import_package_dir(ctx, &go.packages, first, &node.file_path).flatten())
        }
        None if is_go_builtin_field_type(first) => return Some(None),
        None => (first, go.packages.bare_type_dir(ctx, first, &node.file_path)),
    };
    Some(dir.map(|dir| GoTypeRef { name: name.to_string(), dir }))
}
