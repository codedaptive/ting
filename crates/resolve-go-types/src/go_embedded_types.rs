//! `go_embedded_types`: the project types a Go struct or interface embeds.

use std::rc::Rc;
use std::sync::LazyLock;

use regex::Regex;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

use resolve_go_packages::go_import_package_dir;
use resolve_go_memo::GoMemo;
use crate::go_decl_lines::go_decl_lines;
use resolve_go_memo::GoTypeRef;

/// A `{ … }` holding no other braces: a nested anonymous struct's members.
static NESTED: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"\{[^{}]*\}").ok());

/// A member that is nothing but a type, perhaps a pointer, qualified, with type arguments or tagged.
static EMBEDDED: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(
        r#"^\s*\*?\s*([A-Za-z_][A-Za-z0-9_]*)(?:\.([A-Za-z_][A-Za-z0-9_]*))?\s*(?:\[[^\]]*\])?\s*(?:`[^`]*`|"[^"]*")?\s*$"#,
    )
    .ok()
});

/// The project types the Go struct or interface `node` embeds, read from its own declaration: a member that is
/// nothing but a type (`BaseAPI`, `*cached.BaseManager`, `ReadView`, optionally tagged), one per line or
/// `;`-separated (`type EphemeralKV struct{ RemoteKV }`), each with the directory of the package that declares it
/// (fork `goEmbeddedTypes`, `src/resolution/name-matcher.ts:25990-26028`). An embedded type from outside the module
/// (`suite.Suite`, `sync.Mutex`) has no project methods and is left out, as is anything whose package can't be told.
/// Kept per node id in `go`.
pub(crate) fn go_embedded_types(node: &Node, ctx: &dyn ResolutionContext, go: &GoMemo) -> Rc<Vec<GoTypeRef>> {
    if let Some(hit) = go.embeds.borrow().get(&node.id) {
        return Rc::clone(hit);
    }
    let found = Rc::new(read_embedded(node, ctx, go));
    go.embeds.borrow_mut().insert(node.id.clone(), Rc::clone(&found));
    found
}

/// `go_embedded_types`' answer, read from the declaration's body.
fn read_embedded(node: &Node, ctx: &dyn ResolutionContext, go: &GoMemo) -> Vec<GoTypeRef> {
    let (Some(nested), Some(embedded)) = (NESTED.as_ref(), EMBEDDED.as_ref()) else { return Vec::new() };
    let decl = go_decl_lines(node, go.packages.lines(ctx, &node.file_path).as_deref(), false).join("\n");
    let (Some(open), Some(close)) = (decl.find('{'), decl.rfind('}')) else { return Vec::new() };
    if close <= open {
        return Vec::new();
    }
    let mut body = decl[open + 1..close].to_string();
    while nested.is_match(&body) {
        body = nested.replace_all(&body, "").into_owned();
    }
    body.split(['\n', ';'])
        .filter_map(|member| embedded.captures(member))
        .filter_map(|m| {
            let first = &m[1];
            let (name, dir) = match m.get(2) {
                Some(second) => {
                    (second.as_str(), go_import_package_dir(ctx, &go.packages, first, &node.file_path).flatten())
                }
                None => (first, go.packages.bare_type_dir(ctx, first, &node.file_path)),
            };
            Some(GoTypeRef { name: name.to_string(), dir: dir? })
        })
        .collect()
}
