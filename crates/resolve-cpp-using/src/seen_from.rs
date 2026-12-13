//! `seen_from`: whether a C or C++ declaration is one the code at a name's site can see.

use resolve_cpp_syntax::cpp_parent_scope;
use resolve_base_model::context::ResolutionContext;
use shared_model::{Node, NodeKind};

/// A C or C++ source file's extensions (fork `SOURCE_FILE`, cpp-supertypes.ts:76, case-insensitive): what such a file
/// defines belongs to its own translation unit.
const SOURCE_EXTENSIONS: [&str; 7] = ["c", "cc", "cpp", "cxx", "c++", "cu", "metal"];

fn is_source_file(path: &str) -> bool {
    path.rsplit_once('.')
        .is_some_and(|(_, ext)| SOURCE_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()))
}

/// The function or method `n` is local to: one named by `n`'s parent scope, in `n`'s file, whose lines hold `n`'s
/// first line (fork `cppFunctionAround`, cpp-supertypes.ts:125-136). None for a type of a namespace or a class.
fn function_around(n: &Node, ctx: &dyn ResolutionContext) -> Option<Node> {
    let scope = cpp_parent_scope(&n.qualified_name);
    if scope.is_empty() {
        return None;
    }
    ctx.get_nodes_by_qualified_name(scope).into_iter().find(|f| {
        matches!(f.kind, NodeKind::Function | NodeKind::Method)
            && f.file_path == n.file_path
            && f.start_line <= n.start_line
            && f.end_line >= n.start_line
    })
}

/// Whether code written at `line` of `file`, in the translation unit of `unit`, sees `n` (fork `seenFrom` and
/// `visibleFrom`, cpp-supertypes.ts:107-114, :142-144): `n` is in `file` or `unit` or in a header, and a type local
/// to a function counts only inside that function's lines (every gtest `TEST_F` body in a namespace is `ns::TEST_F`,
/// so one body's local type would otherwise pass for another's).
pub fn seen_from(n: &Node, file: &str, unit: &str, line: u32, ctx: &dyn ResolutionContext) -> bool {
    if n.file_path != file && n.file_path != unit && is_source_file(&n.file_path) {
        return false;
    }
    function_around(n, ctx)
        .is_none_or(|f| f.file_path == file && f.start_line <= line && line <= f.end_line)
}
