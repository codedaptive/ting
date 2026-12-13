//! Kotlin's pre-parse, properties, accessors, `fun interface` recovery, bodies, class kinds, extension receivers,
//! imports and packages (kotlin.ts:264-577 at 4fdda779, `kotlinExtractor`).

use super::interfaces::is_fun_interface_node;
use super::kotlin_accessor_owner::kotlin_accessor_owner;
use super::kotlin_property_kind::kotlin_property_kind;
use super::kotlin_receiver_type::kotlin_receiver_type;
use super::kotlin_resolve_body::kotlin_resolve_body;
use super::visit_kotlin_fun_interface::visit_kotlin_fun_interface;
use super::visit_kotlin_property::visit_kotlin_property;
use super::KotlinExtractor;
use extract_preparse_text::pre_parse;
use ::extract_base::is_js_whitespace;
use ::extract_base::tree_sitter::{ExtractorContext, ImportHookOutcome, ImportInfo, LanguageHooks};
use ::shared::{Language, NodeKind};
use ::tree_sitter::Node;
use std::borrow::Cow;
use ::extract_base::tree_sitter::WalkSource;

impl LanguageHooks for KotlinExtractor {
    fn pre_parse<'a>(&self, source: &'a str, path: &str) -> Cow<'a, str> {
        pre_parse(path, source, Language::Kotlin)
    }
    /// An own-line accessor is consumed when its owner mints a node, which walked it (kotlin.ts:344-351); a
    /// destructured or local owner mints none, so its accessors fall through. A `lambda_literal` after a
    /// `fun interface` ERROR is that interface's body, already walked (kotlin.ts:358-363).
    fn visit_node(&self, node: Node, ctx: &mut ExtractorContext) -> bool {
        match node.kind() {
            "property_declaration" => visit_kotlin_property(node, ctx),
            "getter" | "setter" => {
                kotlin_accessor_owner(node).is_some_and(|owner| kotlin_property_kind(owner, &ctx.walk_source()).is_some())
            }
            "lambda_literal" => node
                .prev_sibling()
                .is_some_and(|prev| prev.kind() == "ERROR" && is_fun_interface_node(prev, &ctx.walk_source())),
            "ERROR" | "function_declaration" => visit_kotlin_fun_interface(node, ctx),
            _ => false,
        }
    }
    fn resolve_body<'a>(&self, node: Node<'a>, _field: &str) -> Option<Node<'a>> {
        kotlin_resolve_body(node)
    }
    /// `class_declaration` carries classes, interfaces and enums; a keyword child tells them apart (kotlin.ts:462-475).
    fn classify_class(&self, node: Node) -> NodeKind {
        for child in node.children(&mut node.walk()) {
            match child.kind() {
                "interface" => return NodeKind::Interface,
                "enum" => return NodeKind::Enum,
                _ => {}
            }
        }
        NodeKind::Class
    }
    fn receiver_type(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        kotlin_receiver_type(node, source)
    }
    /// The module is the dotted `identifier`, without an alias or `.*` (kotlin.ts:563-570).
    fn extract_import(&self, node: Node, source: &WalkSource<'_>, _ctx: &mut ExtractorContext) -> ImportHookOutcome {
        let Some(identifier) = node.named_children(&mut node.walk()).find(|c| c.kind() == "identifier") else {
            return ImportHookOutcome::Declined;
        };
        ImportHookOutcome::Handled(ImportInfo {
            module_name: source.node_text(identifier).to_string(),
            signature: source.node_text(node).trim_matches(is_js_whitespace).to_string(),
            handled_refs: false,
        })
    }
    /// The dotted `identifier` of a `package_header` (kotlin.ts:572-576).
    fn extract_package(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        let id = node.named_children(&mut node.walk()).find(|c| c.kind() == "identifier")?;
        Some(source.node_text(id).trim_matches(is_js_whitespace).to_string())
    }
}
