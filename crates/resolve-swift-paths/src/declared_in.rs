//! `declared_in`: does a member lie in a type declaration's body?

use shared_model::Node;

/// Whether `member` lies in the body of the type declaration `ty`: same file, inside its lines (fork `declaredIn`).
pub fn declared_in(member: &Node, ty: &Node) -> bool {
    member.file_path == ty.file_path
        && member.start_line >= ty.start_line
        && member.end_line <= ty.end_line
}
