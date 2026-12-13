//! Shared call-local fixtures for the source-planning and delivery siblings.

use shared::{Language, Node, NodeKind};

pub(crate) fn sym(name: &str, start: u32, end: u32) -> Node {
    let mut n = ::tool_support_project::test_project::node(name, NodeKind::Function, "a.ts", Language::Typescript);
    n.start_line = start;
    n.end_line = end;
    n
}
