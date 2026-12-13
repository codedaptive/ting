//! The real name of `MACRO_NAME(real_name, typed args…) { body }`, which tree-sitter names after the macro
//! (c-cpp.ts `recoverCppMacroDefinedName` at 4fdda779). Narrow on purpose: an ALL-CAPS name with an underscore, a
//! lone lowercase-bearing identifier first, at least one more argument, and no other lone identifier (gtest's
//! `TEST_F(Fixture, Name)` bails).

use ::tree_sitter::Node;
use regex::Regex;
use std::sync::LazyLock;
use ::extract_base::tree_sitter::WalkSource;

static MACRO_SHAPED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[A-Z][A-Z0-9]*(?:_[A-Z0-9]+)+$").unwrap_or_else(|err| panic!("invalid macro name regex: {err}"))
});

pub(super) fn recover_cpp_macro_defined_name(node: Node, source: &WalkSource<'_>) -> Option<String> {
    if node.kind() != "function_definition" {
        return None;
    }
    let declarator = node.child_by_field_name("declarator").filter(|d| d.kind() == "function_declarator")?;
    let inner = declarator.child_by_field_name("declarator").filter(|d| d.kind() == "identifier")?;
    if !MACRO_SHAPED.is_match(source.node_text(inner)) {
        return None;
    }
    let params = declarator.child_by_field_name("parameters").filter(|p| p.named_child_count() >= 2)?;
    let lone_ident = |p: Node| -> Option<String> {
        let only = p.named_child(0).filter(|c| c.kind() == "type_identifier")?;
        (p.kind() == "parameter_declaration" && p.named_child_count() == 1)
            .then(|| source.node_text(only).to_string())
    };
    let name = params.named_child(0).and_then(lone_ident)?;
    if !name.chars().any(|c| c.is_ascii_lowercase()) {
        return None;
    }
    if params.named_children(&mut params.walk()).skip(1).any(|p| lone_ident(p).is_some()) {
        return None;
    }
    Some(name)
}
