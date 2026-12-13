//! Each grammar's switch/match case names its actual selector and written arm, without simulating fallthrough.
use crate::{
    branch_case_c, branch_case_csharp_arm, branch_case_csharp_section, branch_case_go, branch_case_java,
    branch_case_js, branch_case_kotlin, branch_case_python, branch_case_swift, BranchGuard,
};
use tree_sitter::Node;
pub(crate) fn branch_case_guard(
    parent: Node<'_>,
    child: Node<'_>,
    source: &str,
    language: &str,
) -> Option<BranchGuard> {
    match parent.kind() {
        "switch_case" | "switch_default" => branch_case_js(parent, child, source),
        "case_statement" => branch_case_c(parent, child, source),
        "expression_case" | "type_case" | "communication_case" | "default_case" => {
            branch_case_go(parent, child, source)
        }
        "switch_entry" => branch_case_swift(parent, child, source),
        "when_entry" => branch_case_kotlin(parent, child, source),
        "case_clause" if language == "python" => branch_case_python(parent, child, source),
        "switch_block_statement_group" | "switch_rule" => branch_case_java(parent, child, source),
        "switch_section" => branch_case_csharp_section(parent, child, source),
        "switch_expression_arm" => branch_case_csharp_arm(parent, child, source),
        _ => None,
    }
}

pub(crate) fn branch_case_grandparent<'a>(node: Node<'a>) -> Option<Node<'a>> {
    node.parent()?.parent()
}
