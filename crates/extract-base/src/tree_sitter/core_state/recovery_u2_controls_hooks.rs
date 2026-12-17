// codechi:test zit
//! Recovery U2, controls: the LanguageHooks methods are wired when a configuration supplies them and fall back to the
//! trait default otherwise. Each case binds its own native grammar and asserts the walker's output, not the hook's
//! return value. The classify-method and body-docstring controls are drafted in the staged method-kind and docstring
//! tests and are not repeated here.

use super::native_fixture::Native;
use super::observe::{all_refs, extract_checked, kinds_named};
use crate::tree_sitter::ExtractorContext;
use crate::tree_sitter::LanguageHooks;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::tree_sitter::Node;
use std::borrow::Cow;
use crate::tree_sitter::WalkSource;

fn hooked(hooks: impl LanguageHooks + 'static, configure: impl FnOnce(&mut Native)) -> Native {
    let mut native = Native::new("rust", Language::Rust);
    configure(&mut native);
    native.hooks = Box::new(hooks);
    native
}

fn hooked_typescript(hooks: impl LanguageHooks + 'static, configure: impl FnOnce(&mut Native)) -> Native {
    let mut native = Native::new("typescript", Language::Typescript);
    configure(&mut native);
    native.hooks = Box::new(hooks);
    native
}

struct RenameF;
impl LanguageHooks for RenameF {
    fn pre_parse<'a>(&self, source: &'a str, _path: &str) -> Cow<'a, str> {
        Cow::Owned(source.replace("fn f", "fn g"))
    }
}

struct ConsumeFunctions;
impl LanguageHooks for ConsumeFunctions {
    fn visit_node(&self, node: Node, _ctx: &mut ExtractorContext) -> bool {
        node.kind() == "function_item"
    }
}

struct NoCalls;
impl LanguageHooks for NoCalls {
    fn extract_call(&self, node: Node, _ctx: &mut ExtractorContext) -> bool {
        node.kind() == "call_expression"
    }
}

struct AsInterface;
impl LanguageHooks for AsInterface {
    fn classify_class(&self, _node: Node) -> NodeKind {
        NodeKind::Interface
    }
}

struct AliasStruct;
impl LanguageHooks for AliasStruct {
    fn type_alias_kind(&self, _node: Node, _source: &WalkSource<'_>) -> Option<NodeKind> {
        Some(NodeKind::Struct)
    }
}

struct SynthesizeMethod;
impl LanguageHooks for SynthesizeMethod {
    fn synthesize_members(&self, node: Node, ctx: &mut ExtractorContext) {
        ctx.create_node(NodeKind::Method, "synth", node, Default::default());
    }
}

struct BareCallBar;
impl LanguageHooks for BareCallBar {
    fn bare_call(&self, node: Node, _source: &WalkSource<'_>) -> Option<String> {
        matches!(node.kind(), "call_expression" | "macro_invocation").then(|| "bar".to_string())
    }
}

struct BeginFileMarker;
impl LanguageHooks for BeginFileMarker {
    fn begin_file(&self, root: Node, ctx: &mut ExtractorContext) {
        ctx.create_node(NodeKind::Constant, "marker", root, Default::default());
    }
}

struct ForcedName;
impl LanguageHooks for ForcedName {
    fn resolve_name(&self, node: Node, _source: &WalkSource<'_>) -> Option<String> {
        (node.kind() == "function_item").then(|| "forced".to_string())
    }
}

struct MangleSuffix;
impl LanguageHooks for MangleSuffix {
    fn recover_mangled_name(&self, name: String) -> String {
        format!("{name}_r")
    }
}

struct NamedProperty;
impl LanguageHooks for NamedProperty {
    fn property_name(&self, node: Node, _source: &WalkSource<'_>) -> Option<String> {
        (node.kind() == "public_field_definition").then(|| "named".to_string())
    }
}

struct BodyFromHook;
impl LanguageHooks for BodyFromHook {
    fn resolve_body<'a>(&self, node: Node<'a>, _field: &str) -> Option<Node<'a>> {
        node.child_by_field_name("body")
    }
}

struct MisparsedF;
impl LanguageHooks for MisparsedF {
    fn misparsed_function(&self, name: &str, _node: Node, _source: &WalkSource<'_>) -> bool {
        name == "f"
    }
}

struct AmbientFunction;
impl LanguageHooks for AmbientFunction {
    fn is_ambient_function(&self, _node: Node, _file_path: &str) -> bool {
        true
    }
}

struct PackageMod;
impl LanguageHooks for PackageMod {
    fn extract_package(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        node.child_by_field_name("name").map(|name| source.node_text(name).to_string())
    }
}

// Expected: pre_parse rewrites the text the walk reads, so the renamed function is extracted and the original is not.
#[test]
fn recovery_u2_pre_parse_rewrites_the_source_the_walk_reads() {
    let native = hooked(RenameF, |n| n.functions = &["function_item"]);
    let result = extract_checked("src/test.rs", "fn f() {}", &native);
    assert_eq!(kinds_named(&result, "g"), [NodeKind::Function]);
    assert!(kinds_named(&result, "f").is_empty());
}

// Expected: a true visit_node consumes the declaration, so neither it nor the function nested in its body is extracted.
#[test]
fn recovery_u2_a_true_visit_node_consumes_the_declaration_and_its_children() {
    let native = hooked(ConsumeFunctions, |n| n.functions = &["function_item"]);
    let result = extract_checked("src/test.rs", "fn outer() { fn inner() {} }", &native);
    assert!(kinds_named(&result, "outer").is_empty());
    assert!(kinds_named(&result, "inner").is_empty());
}

// Expected: a true extract_call skips only the default call extraction, so no Calls reference is emitted.
#[test]
fn recovery_u2_a_true_extract_call_emits_no_default_call_reference() {
    let native = hooked(NoCalls, |n| n.functions = &["function_item"]);
    let result = extract_checked("src/test.rs", "fn f() { g(); }", &native);
    assert!(all_refs(&result, EdgeKind::Calls).is_empty());
}

// Expected: classify_class names the kind a class-mapped declaration takes; the default is Class.
#[test]
fn recovery_u2_classify_class_names_the_kind_of_a_class_mapped_declaration() {
    let native = hooked(AsInterface, |n| n.classes = &["struct_item"]);
    assert_eq!(kinds_named(&extract_checked("src/test.rs", "struct S {}", &native), "S"), [NodeKind::Interface]);
}

// Expected: type_alias_kind changes the kind an alias node takes; the default is TypeAlias.
#[test]
fn recovery_u2_type_alias_kind_changes_the_kind_of_an_alias_node() {
    let native = hooked(AliasStruct, |n| n.aliases = &["type_item"]);
    assert_eq!(kinds_named(&extract_checked("src/test.rs", "type T = u8;", &native), "T"), [NodeKind::Struct]);
}

// Expected: synthesize_members runs after a class's members and its created member is a Method of that class.
#[test]
fn recovery_u2_synthesize_members_adds_the_members_the_hook_creates() {
    let native = hooked(SynthesizeMethod, |n| n.classes = &["struct_item"]);
    assert_eq!(kinds_named(&extract_checked("src/test.rs", "struct S {}", &native), "synth"), [NodeKind::Method]);
}

// Guard, covered (tree-sitter.ts:7499-7530): in a body, bare_call is asked only for a node that is not a call or an
// instantiation, so the macro invocation is a `bar` call while the call expression keeps its own callee `g`.
#[test]
fn recovery_u2_bare_call_supplies_the_name_of_a_call() {
    let native = hooked(BareCallBar, |n| n.functions = &["function_item"]);
    let result = extract_checked("src/test.rs", "fn f() { g(); m!(); }", &native);
    assert_eq!(all_refs(&result, EdgeKind::Calls), ["bar", "g"]);
}

// Expected: begin_file runs once before the walk and its created node is in the result.
#[test]
fn recovery_u2_begin_file_runs_before_the_walk_and_its_nodes_are_kept() {
    let native = hooked(BeginFileMarker, |_| {});
    assert_eq!(kinds_named(&extract_checked("src/test.rs", "fn f() {}", &native), "marker"), [NodeKind::Constant]);
}

// Expected: a non-empty resolve_name result names the declaration in place of the configured name field.
#[test]
fn recovery_u2_resolve_name_names_the_declaration_in_place_of_the_field() {
    let native = hooked(ForcedName, |n| n.functions = &["function_item"]);
    let result = extract_checked("src/test.rs", "fn f() {}", &native);
    assert_eq!(kinds_named(&result, "forced"), [NodeKind::Function]);
    assert!(kinds_named(&result, "f").is_empty());
}

// Expected: recover_mangled_name transforms the name the walker reads before it is stored.
#[test]
fn recovery_u2_recover_mangled_name_transforms_the_stored_name() {
    let native = hooked(MangleSuffix, |n| n.functions = &["function_item"]);
    assert_eq!(kinds_named(&extract_checked("src/test.rs", "fn f() {}", &native), "f_r"), [NodeKind::Function]);
}

// Expected: a property_name hook names a property in place of the field, under the same class.
#[test]
fn recovery_u2_property_name_hook_names_a_property() {
    let native = hooked_typescript(NamedProperty, |n| {
        n.classes = &["class_declaration"];
        n.properties = &["public_field_definition"];
    });
    let result = extract_checked("src/test.ts", "class C { x = 1; }", &native);
    assert_eq!(kinds_named(&result, "named"), [NodeKind::Property]);
    assert!(kinds_named(&result, "x").is_empty());
}

// Expected: resolve_body supplies the body the walk reads when the configured body field names nothing.
#[test]
fn recovery_u2_resolve_body_supplies_the_body_when_the_field_is_missing() {
    let native = hooked(BodyFromHook, |n| {
        n.functions = &["function_item"];
        n.body = "absent";
    });
    let result = extract_checked("src/test.rs", "fn f() { g(); }", &native);
    assert_eq!(all_refs(&result, EdgeKind::Calls), ["g"]);
}

// Expected: a misparsed function mints no node, but its body is still walked so its calls are kept.
#[test]
fn recovery_u2_a_misparsed_function_mints_no_node_and_keeps_its_body_calls() {
    let native = hooked(MisparsedF, |n| n.functions = &["function_item"]);
    let result = extract_checked("src/test.rs", "fn f() { g(); }", &native);
    assert!(kinds_named(&result, "f").is_empty());
    assert!(all_refs(&result, EdgeKind::Calls).contains(&"g"));
}

// Expected: a true is_ambient_function mints a bodiless TypeScript declare-function as a Function.
#[test]
fn recovery_u2_an_ambient_function_is_minted_as_a_function() {
    let native = hooked_typescript(AmbientFunction, |_| {});
    let result = extract_checked("src/test.ts", "declare function f(): void;", &native);
    assert_eq!(kinds_named(&result, "f"), [NodeKind::Function]);
}

// Expected: without the ambient hook, the same bodiless declaration mints no function when no function type maps it.
#[test]
fn recovery_u2_an_ambient_function_needs_the_hook_to_be_minted() {
    let native = hooked_typescript((), |_| {});
    let result = extract_checked("src/test.ts", "declare function f(): void;", &native);
    assert!(kinds_named(&result, "f").is_empty());
}

// Guard, covered (tree-sitter.ts:2143-2162, 1048-1049): extract_package names the namespace of the first root child
// of a package type, and that namespace scopes every top-level declaration, so `f` after it is `m::f`.
#[test]
fn recovery_u2_extract_package_names_the_package_node() {
    let native = hooked(PackageMod, |n| {
        n.functions = &["function_item"];
        n.packages = &["mod_item"];
    });
    let result = extract_checked("src/test.rs", "mod m {} fn f() {}", &native);
    assert_eq!(kinds_named(&result, "m"), [NodeKind::Namespace]);
    assert_eq!(
        result.nodes.iter().find(|n| n.name == "f").map(|n| n.qualified_name.as_str()),
        Some("m::f")
    );
}
