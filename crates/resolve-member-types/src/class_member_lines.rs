//! `class_member_lines`: the lines of a class body that declare its members.

use crate::class_member_lines_shared::class_member_lines_shared;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

/// The class's own member-declaration lines, each with the brace depth it starts at (fork
/// `classMemberLines`), as an owned copy of the lines `class_member_lines_shared` returns (it
/// remembers them within a resolver run): the header (depth 0, a primary constructor's parameters)
/// and the body (depth 1), with string contents emptied to `""` and comments dropped; method,
/// accessor and indexer bodies and nested types are deeper and left out, as are blank lines.
pub fn class_member_lines(cls: &Node, ctx: &dyn ResolutionContext) -> Vec<(String, u32)> {
    class_member_lines_shared(cls, ctx).to_vec()
}
