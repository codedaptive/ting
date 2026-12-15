//! Dart's walker hooks, fork 4fdda779 languages/dart.ts:558-666, 724-836. Dart has no preParse, so
//! `pre_parse` stays at the trait default.

use super::constructors::dart_ctor_info;
use super::constructors::is_dart_bodiless_ctor;
use super::dart_bare_call::dart_bare_call;
use super::dart_member_read::dart_member_read;
use super::extract_dart_constant::extract_dart_constant;
use super::extract_dart_import::extract_dart_import;
use super::link_dart_declared_types::link_dart_declared_types;
use super::members::is_dart_field_or_top_level_entry;
use crate::syntax::named_child_of_kind;
use super::DartExtractor;
use ::tree_sitter::Node;
use extract_base_context::{ExtractorContext, ImportHookOutcome, LanguageHooks};
use crate::positions::WalkSource;
use crate::syntax::dart_type_alias_name;

impl LanguageHooks for DartExtractor {
    /// A field's or top-level variable's initializer is code its class or the file runs: neither declaration
    /// mints a node to own it, so it is walked under the current scope (dart.ts:598-604). Declared types are
    /// linked and the walk goes on.
    fn visit_node(&self, node: Node, ctx: &mut ExtractorContext) -> bool {
        match node.kind() {
            "static_final_declaration" => extract_dart_constant(node, ctx),
            "initialized_identifier" if is_dart_field_or_top_level_entry(node) => ctx.walk_initializer(node, ""),
            _ => {
                link_dart_declared_types(node, ctx);
                return false;
            }
        }
        true
    }
    /// A bodiless member (`Foo._();`, `void m();`) is a `declaration` wrapping its signature, with its dartdoc
    /// and annotations before the wrapper; a signature that opens the declaration takes both from there.
    fn declaration_wrapper<'a>(&self, node: Node<'a>) -> Option<Node<'a>> {
        node.parent()
            .filter(|p| p.kind() == "declaration" && p.named_child(0) == Some(node))
    }
    /// A function's or method's body is the signature's next sibling; a class-like body is the `body` field, or
    /// its `class_body` or `extension_body`.
    fn resolve_body<'a>(&self, node: Node<'a>, field: &str) -> Option<Node<'a>> {
        if matches!(node.kind(), "function_signature" | "method_signature") {
            return node.next_named_sibling().filter(|n| n.kind() == "function_body");
        }
        node.child_by_field_name(field).or_else(|| {
            node.named_children(&mut node.walk())
                .find(|c| matches!(c.kind(), "class_body" | "extension_body"))
        })
    }
    /// The unnamed constructor `Foo()` mints no `Foo::Foo` node: a `Foo(...)` call instantiates the class.
    /// Named constructors stay, so their chains resolve (#750). A bodiless constructor naming no enclosing type
    /// is error recovery's, and skipped.
    fn misparsed_function(&self, _name: &str, node: Node, source: &WalkSource<'_>) -> bool {
        match dart_ctor_info(node, *source) {
            Some((class_name, ctor_name)) => class_name == ctor_name,
            None => is_dart_bodiless_ctor(node.kind()),
        }
    }
    /// A typedef by its alias name, a mixin application `class A = B with C;` by the identifier inside it, a
    /// named constructor by its constructor name (`create` in `factory Foo.create()`, #750).
    fn resolve_name(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        let text = |n: Node| source.node_text(n).to_string();
        match node.kind() {
            "type_alias" => return dart_type_alias_name(node).map(text),
            "class_definition" => {
                if let Some(id) = named_child_of_kind(node, "mixin_application_class").and_then(|a| named_child_of_kind(a, "identifier")) {
                    return Some(text(id));
                }
            }
            _ => {}
        }
        dart_ctor_info(node, *source)
            .filter(|(class_name, ctor_name)| class_name != ctor_name)
            .map(|(_, ctor_name)| ctor_name.to_string())
    }
    fn extract_import(&self, node: Node, statement_source: &WalkSource<'_>, _ctx: &mut ExtractorContext) -> ImportHookOutcome {
        extract_dart_import(node, statement_source)
    }
    fn bare_call(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        dart_bare_call(node, source)
    }
    fn member_read<'tree>(
        &self,
        node: Node<'tree>,
        parent: Option<Node<'tree>>,
        source: &WalkSource<'_>,
    ) -> Option<(String, Node<'tree>)> {
        dart_member_read(node, parent, source)
    }
}
