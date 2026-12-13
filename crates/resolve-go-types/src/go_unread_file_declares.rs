//! `go_unread_file_declares`: whether a Go method is declared in a file of its package the index couldn't read.

use resolve_base_model::context::ResolutionContext;

use resolve_go_memo::GoMemo;
use crate::go_unread_file_methods::go_unread_file_methods;
use crate::go_unread_package_files::go_unread_package_files;

/// Whether a file of the Go package in `dir` that the index couldn't read declares `type_name`'s method
/// `method_name`, or can't be read either: the method is then missing from the graph, and the one an embedded type
/// has is not it. kubernetes' 1.7 MB core/v1 generated.pb.go holds `Pod`'s own `String`, `Marshal` and `Unmarshal`.
/// Read from the files' text, so a method that really is promoted, like the `GetName` `ObjectMeta` gives `Pod`,
/// still links (fork `goUnreadFileDeclares`, `src/resolution/name-matcher.ts:27032-27038`).
pub fn go_unread_file_declares(
    type_name: &str,
    method_name: &str,
    dir: &str,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
) -> bool {
    let want = format!("{type_name}::{method_name}");
    go_unread_package_files(dir, ctx, go)
        .iter()
        .any(|f| go_unread_file_methods(f, ctx, go).is_none_or(|methods| methods.contains(&want)))
}
