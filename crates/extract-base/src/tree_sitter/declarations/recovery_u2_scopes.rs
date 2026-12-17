// codechi:test zit
//! Recovery U2, scopes and aggregates: the pinned context helpers (createNode extras, push and pop scope balance), the
//! function and aggregate declaration paths, the bodiless struct opt-in, and the inner enum lookup for a C typedef enum.
//! The error-tree C++ brace-scope branches (visitInCppBraceScope, cppBodyEnd, openCppClassScope) are in
//! recovery_u2_cpp_brace_scopes.rs; only the clean-tree body end is guarded here.

use super::native_fixture::Native;
use super::observe::{extract_checked, kinds_named, node_named};
use crate::tree_sitter::ExtractorContext;
use crate::tree_sitter::LanguageHooks;
use crate::tree_sitter::NodeExtra;
use crate::tree_sitter::WalkerOptions;
use ::shared::Language;
use ::shared::NodeKind;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

struct ScopeProbe;

impl LanguageHooks for ScopeProbe {
    fn begin_file(&self, root: Node, ctx: &mut ExtractorContext) {
        let before = ctx.node_stack.len();
        ctx.push_scope("scope-id".to_string());
        ctx.pop_scope();
        if ctx.node_stack.len() == before {
            ctx.create_node(NodeKind::Constant, "balanced", root, NodeExtra::default());
        }
        let extra = NodeExtra {
            signature: Some("sig".to_string()),
            docstring: Some("doc".to_string()),
            ..Default::default()
        };
        ctx.create_node(NodeKind::Constant, "made", root, extra);
    }
}

// Guard, covered (tree-sitter.ts:1542-1547): on a clean tree there are no brace scopes, so the C++ class ends at its
// closing brace, the tree's own end.
#[test]
fn recovery_u2_a_clean_cpp_class_ends_at_its_closing_brace() {
    let mut native = Native::new("cpp", Language::Cpp);
    native.classes = &["class_specifier"];
    let result = extract_checked("src/A.cpp", "class A {\n  int x;\n};", &native);
    assert_eq!(node_named(&result, "A").map(|n| n.end_line), Some(3));
}

// Expected: the context push and pop of a scope leave node_stack as it was, and a node created from begin_file is kept.
#[test]
fn recovery_u2_context_push_and_pop_scope_leave_the_stack_balanced() {
    let mut native = Native::new("rust", Language::Rust);
    native.hooks = Box::new(ScopeProbe);
    let result = extract_checked("src/test.rs", "fn f() {}", &native);
    assert_eq!(kinds_named(&result, "balanced"), [NodeKind::Constant]);
}

// Expected: createNode stores the extras it is given (signature and docstring) on the node it creates.
#[test]
fn recovery_u2_create_node_stores_the_extras_it_is_given() {
    let mut native = Native::new("rust", Language::Rust);
    native.hooks = Box::new(ScopeProbe);
    let result = extract_checked("src/test.rs", "fn f() {}", &native);
    let made = node_named(&result, "made").expect("made");
    assert_eq!((made.signature.as_deref(), made.docstring.as_deref()), (Some("sig"), Some("doc")));
}

// Expected: a function declaration is a Function named by its name field, with its async modifier in the source.
#[test]
fn recovery_u2_extract_function_mints_a_function_named_by_its_name_field() {
    let mut native = Native::new("rust", Language::Rust);
    native.functions = &["function_item"];
    let result = extract_checked("src/test.rs", "async fn f(a: u8) -> u8 { 1 }", &native);
    assert_eq!(kinds_named(&result, "f"), [NodeKind::Function]);
}

// Expected: a struct with a body is a Struct, and each of its fields is visited as a member of it.
#[test]
fn recovery_u2_extract_aggregate_mints_the_struct_and_visits_its_fields() {
    let mut native = Native::new("rust", Language::Rust);
    native.structs = &["struct_item"];
    native.fields = &["field_declaration"];
    let result = extract_checked("src/test.rs", "struct S { a: u8 }", &native);
    assert_eq!(kinds_named(&result, "S"), [NodeKind::Struct]);
    assert_eq!(kinds_named(&result, "a"), [NodeKind::Field]);
}

// Expected: a bodiless Rust unit struct is skipped by default and kept when the struct opt-in allows bodiless structs.
#[test]
fn recovery_u2_a_bodiless_struct_is_kept_only_when_the_opt_in_allows_it() {
    let mut default = Native::new("rust", Language::Rust);
    default.structs = &["struct_item"];
    assert!(kinds_named(&extract_checked("src/test.rs", "struct Unit;", &default), "Unit").is_empty());
    let mut allowed = Native::new("rust", Language::Rust);
    allowed.structs = &["struct_item"];
    allowed.walker_options = || WalkerOptions {
        allow_bodiless_struct: true,
        ..Default::default()
    };
    assert_eq!(kinds_named(&extract_checked("src/test.rs", "struct Unit;", &allowed), "Unit"), [NodeKind::Struct]);
}

/// Test-only C typedef classification, as the pinned c-cpp.ts:454-471 resolveTypeAliasKind: a typedef whose child is an
/// enum_specifier with a body is an enum.
struct CTypedefEnum;
impl LanguageHooks for CTypedefEnum {
    fn type_alias_kind(&self, node: Node, _source: &WalkSource<'_>) -> Option<NodeKind> {
        let mut cursor = node.walk();
        let found = node
            .named_children(&mut cursor)
            .any(|c| c.kind() == "enum_specifier" && c.child_by_field_name("body").is_some());
        found.then_some(NodeKind::Enum)
    }
}

fn c_typedefs(enums: &'static [&'static str]) -> Native {
    let mut native = Native::new("c", Language::C);
    native.aliases = &["type_definition"];
    native.enums = enums;
    native.members = &["enumerator"];
    native.name = "declarator";
    native.hooks = Box::new(CTypedefEnum);
    native
}

// Guard, covered (tree-sitter.ts:4482-4504, 2129-2135): a C typedef enum is an Enum named by the typedef, and the
// inner enum child found among the enum types holds the members, each owned by the typedef's enum.
#[test]
fn recovery_u2_a_c_typedef_enum_finds_its_inner_enum_child() {
    let result = extract_checked("src/test.c", "typedef enum { RED, GREEN } Color;", &c_typedefs(&["enum_specifier"]));
    assert_eq!(kinds_named(&result, "Color"), [NodeKind::Enum]);
    assert_eq!(node_named(&result, "RED").map(|n| n.qualified_name.as_str()), Some("Color::RED"));
}

// Expected (tree-sitter.ts:4487, 2129-2135): the inner enum is found only among the configured enum types, so with none
// configured the typedef's enum has no inner child and mints no members.
#[test]
fn recovery_u2_a_c_typedef_enum_without_a_mapped_inner_enum_mints_no_members() {
    let result = extract_checked("src/test.c", "typedef enum { RED, GREEN } Color;", &c_typedefs(&[]));
    assert_eq!(kinds_named(&result, "Color"), [NodeKind::Enum]);
    assert!(kinds_named(&result, "RED").is_empty());
}
