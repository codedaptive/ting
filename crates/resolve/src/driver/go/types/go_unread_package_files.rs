//! `go_unread_package_files`: the files of a Go package the index read nothing from.

use std::collections::HashMap;
use std::rc::Rc;

use ::resolve_base::context::ResolutionContext;

use super::super::{go_package_dir, GoMemo};

/// The non-test `.go` files of the package in `dir` that the index read nothing from: one over the size limit, like
/// kubernetes' 1.7 MB core/v1 generated.pb.go, or one that would not parse, whose types' methods are missing from
/// the graph (fork `goUnreadPackageFiles`, `src/resolution/name-matcher.ts:27044-27072`). A file counts as read when
/// it holds a node named after its base name, its file node (the fork asks `getNodesInFileNamed`). A test file's
/// methods are no other code's to call. The indexed files are grouped by package once, the answer kept per `dir`.
pub(crate) fn go_unread_package_files(dir: &str, ctx: &dyn ResolutionContext, go: &GoMemo) -> Rc<Vec<String>> {
    if let Some(hit) = go.unread_files.borrow().get(dir) {
        return Rc::clone(hit);
    }
    let files = go.package_files.get_or_init(|| by_package(ctx.get_all_files()));
    let unread: Rc<Vec<String>> = Rc::new(
        files
            .get(dir)
            .into_iter()
            .flatten()
            .filter(|f| {
                let base = f.rsplit('/').next().unwrap_or(f);
                !ctx.shared_nodes_in_file(f).iter().any(|n| n.name == base)
            })
            .cloned()
            .collect(),
    );
    go.unread_files.borrow_mut().insert(dir.to_string(), Rc::clone(&unread));
    unread
}

/// `files`' non-test `.go` files, grouped by package directory in their given order.
fn by_package(files: Vec<String>) -> HashMap<String, Vec<String>> {
    let mut grouped: HashMap<String, Vec<String>> = HashMap::new();
    for f in files.into_iter().filter(|f| f.ends_with(".go") && !f.ends_with("_test.go") && !::shared::is_declared_test(f)) {
        grouped.entry(go_package_dir(&f)).or_default().push(f);
    }
    grouped
}
