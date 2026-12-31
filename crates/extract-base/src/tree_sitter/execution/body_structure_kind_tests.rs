// codechi:test zit
//! `body_structure_kind` asked of native nodes from inside a real extraction (f2b04c92 tree-sitter.ts:7710-7736,
//! isClassTypeNode 2689-2692). The hook runs at the file root and returns true, so the walker adds nothing.

use crate::tree_sitter::members_types::native_fixture::Native;
use crate::tree_sitter::members_types::sibling_test_support::find;
use crate::tree_sitter::extract_tree_sitter;
use crate::tree_sitter::ExtractorContext;
use crate::tree_sitter::LanguageHooks;
use crate::tree_sitter::WalkerOptions;
use ::shared::Language;
use ::shared::NodeKind;
use ::tree_sitter::Node;

struct Probe {
    check: fn(&ExtractorContext, Node),
    class_kind: NodeKind,
}

impl LanguageHooks for Probe {
    fn visit_node(&self, node: Node, ctx: &mut ExtractorContext) -> bool {
        (self.check)(ctx, node);
        true
    }
    fn classify_class(&self, _node: Node) -> NodeKind {
        self.class_kind
    }
}

fn probe(native: Native, class_kind: NodeKind, source: &str, check: fn(&ExtractorContext, Node)) {
    let native = Native { hooks: Box::new(Probe { check, class_kind }), ..native };
    extract_tree_sitter("src/probe", source, &native);
}

fn typescript() -> Native {
    Native {
        classes: &["class_declaration", "class"],
        interfaces: &["interface_declaration"],
        ..Native::bound("typescript", Language::Typescript)
    }
}

// Pinned (tree-sitter.ts:2689-2692): a JS-family `class` with no name is a class expression, not a structure.
#[test]
fn unnamed_class_expression_is_no_structure() {
    probe(typescript(), NodeKind::Class, "register(class extends Base {});", |ctx, root| {
        assert_eq!(ctx.body_structure_kind(find(root, "class").expect("class")), None);
    });
}

// Pinned (tree-sitter.ts:2689-2692, 7709-7717): a named class expression is a class, classified by the hook.
#[test]
fn class_takes_the_hook_classification() {
    probe(typescript(), NodeKind::Struct, "const C = class Named {};\nclass D {}\n", |ctx, root| {
        assert_eq!(ctx.body_structure_kind(find(root, "class").expect("class")), Some(NodeKind::Struct));
        assert_eq!(ctx.body_structure_kind(find(root, "class_declaration").expect("decl")), Some(NodeKind::Struct));
    });
}

// Pinned (tree-sitter.ts:7719-7730): struct, union and enum nodes take their own kinds; an alias is no structure.
#[test]
fn struct_union_and_enum_take_their_kinds() {
    let rust = Native {
        structs: &["struct_item"],
        unions: &["union_item"],
        enums: &["enum_item"],
        aliases: &["type_item"],
        ..Native::bound("rust", Language::Rust)
    };
    let source = "struct S;\nunion U { a: u32 }\nenum E { A }\ntype T = u8;\n";
    probe(rust, NodeKind::Class, source, |ctx, root| {
        let kind = |k: &str| ctx.body_structure_kind(find(root, k).expect(k));
        assert_eq!(kind("struct_item"), Some(NodeKind::Struct));
        assert_eq!(kind("union_item"), Some(NodeKind::Union));
        assert_eq!(kind("enum_item"), Some(NodeKind::Enum));
        assert_eq!(kind("type_item"), None);
    });
}

fn trait_interfaces() -> WalkerOptions {
    WalkerOptions { interface_kind: Some(NodeKind::Trait), ..WalkerOptions::default() }
}

// Pinned (tree-sitter.ts:7731-7734, extractInterface 2883): an interface takes the language's interface kind,
// `interface` by default.
#[test]
fn interface_takes_the_language_interface_kind() {
    probe(typescript(), NodeKind::Class, "interface I {}\n", |ctx, root| {
        let interface = find(root, "interface_declaration").expect("interface");
        assert_eq!(ctx.body_structure_kind(interface), Some(NodeKind::Interface));
    });
    let traits = Native { walker_options: trait_interfaces, ..typescript() };
    probe(traits, NodeKind::Class, "interface I {}\n", |ctx, root| {
        let interface = find(root, "interface_declaration").expect("interface");
        assert_eq!(ctx.body_structure_kind(interface), Some(NodeKind::Trait));
    });
}
