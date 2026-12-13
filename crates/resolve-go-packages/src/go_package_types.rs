//! `go_package_types`: the declarations of a Go type in one package.

use resolve_base_model::context::ResolutionContext;
use shared_model::{Language, Node};

use crate::go_package_dir::go_package_dir;
use crate::is_go_type_kind::is_go_type_kind;

/// The Go type declarations (struct, interface, type alias) named `name` in the package at directory `pkg_dir`, in
/// index order (fork `src/resolution/name-matcher.ts:25984-25988`, `goPackageTypes`).
pub fn go_package_types(ctx: &dyn ResolutionContext, name: &str, pkg_dir: &str) -> Vec<Node> {
    ctx.get_nodes_by_name(name)
        .into_iter()
        .filter(|n| n.language == Language::Go && is_go_type_kind(n.kind) && go_package_dir(&n.file_path) == pkg_dir)
        .collect()
}
