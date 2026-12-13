//! `find_go_package_member`: the exported member a Go import's project package declares.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::{Language, Node, NodeKind};

use resolve_go_packages::{GoImport, go_package_dir};
use resolve_go_memo::GoMemo;

/// The first exported Go node named `member`, in the order `ctx` returns them, declared directly in the project
/// directory `import` maps to from `r`'s file: matched on the immediate directory, so `pkga.FuncX` never lands on a
/// `FuncX` in `pkga/subpkg/`. A method is no member of its package and is skipped. `None` when the import is no
/// project package (fork `findGoPackageMember`, `src/resolution/import-resolver.ts:4211-4241`); each caller tags the
/// node with its own confidence and resolver.
pub fn find_go_package_member(
    member: &str,
    import: &GoImport,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &GoMemo,
) -> Option<Node> {
    let pkg_dir = memo.packages.package_dir(ctx, &import.source, &r.file_path)?;
    ctx.get_nodes_by_name(member).into_iter().find(|n| {
        n.language == Language::Go
            && n.is_exported == Some(true)
            && n.kind != NodeKind::Method
            && go_package_dir(&n.file_path) == pkg_dir
    })
}
