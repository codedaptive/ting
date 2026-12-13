use extract_base_body::extract_static_member_ref;
use extract_base_context::{ExtractorContext, LanguageExtractor, LanguageHooks};
use extract_base_positions::WalkSource;
use extract_base_walker::extract_tree_sitter;
use shared::{EdgeKind, Language, ReferenceKind};
use tree_sitter::Node;

struct Probe {
    language: Language,
    self_type: Option<&'static str>,
}

impl LanguageExtractor for Probe {
    fn grammar(&self) -> tree_sitter::Language {
        kernel::langs::grammar_for(self.language.as_str()).unwrap()
    }
    fn language(&self) -> Language {
        self.language
    }
    fn hooks(&self) -> &dyn LanguageHooks {
        self
    }
    fn call_types(&self) -> &'static [&'static str] {
        match self.language {
            Language::Java => &["method_invocation"],
            Language::Csharp => &["invocation_expression"],
            Language::Php => &["function_call_expression"],
            Language::Dart => &[],
            _ => &["call_expression"],
        }
    }
}

/// Run only the static member pass so unrelated type references cannot satisfy the assertions.
impl LanguageHooks for Probe {
    fn visit_node(&self, node: Node, ctx: &mut ExtractorContext) -> bool {
        visit_members(node, ctx);
        true
    }
    fn receiver_type(&self, _node: Node, _source: &WalkSource<'_>) -> Option<String> {
        self.self_type.map(String::from)
    }
}

fn visit_members(node: Node, ctx: &mut ExtractorContext) {
    extract_static_member_ref(ctx, node, node.parent());
    for child in node.named_children(&mut node.walk()) {
        visit_members(child, ctx);
    }
}

fn references_with(language: Language, self_type: Option<&'static str>, source: &str) -> Vec<(String, u32, u32)> {
    let result = extract_tree_sitter("src/probe", source, &Probe { language, self_type });
    assert!(result.errors.is_empty(), "{:?}", result.errors);
    result
        .unresolved_references
        .into_iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::References))
        .map(|r| (r.reference_name, r.line, r.column))
        .collect()
}

fn references(language: Language, source: &str) -> Vec<(String, u32, u32)> {
    references_with(language, None, source)
}

fn at(name: &str, line: u32, column: u32) -> (String, u32, u32) {
    (name.to_string(), line, column)
}

// Pinned (tree-sitter.ts:6803-6834): a Java field read on a capitalized receiver references the receiver; a
// lowercase receiver and a nested access's outer read do not.
#[test]
fn java_static_field_read_references_its_type() {
    let source = "class K {\n  void m() {\n    int x = Color.RED;\n    int y = foo.bar;\n    int z = a.B.c;\n  }\n}\n";
    assert_eq!(references(Language::Java, source), [at("Color", 3, 12)]);
}

// Pinned (tree-sitter.ts:6806-6813): a member access that is a call's callee is skipped.
#[test]
fn csharp_callee_access_is_skipped() {
    let source = "class K {\n  void M() {\n    var x = Color.Red;\n    Console.WriteLine(x);\n  }\n}\n";
    assert_eq!(references(Language::Csharp, source), [at("Color", 3, 12)]);
}

// Pinned (tree-sitter.ts:6818-6822): a Kotlin navigation reads its receiver from its first named child.
#[test]
fn kotlin_navigation_read_references_its_type() {
    assert_eq!(references(Language::Kotlin, "val x = Color.RED\n"), [at("Color", 1, 8)]);
}

// Pinned (tree-sitter.ts:6824-6826): Swift binds a prefix operator to the head, which is peeled off.
#[test]
fn swift_prefixed_head_is_peeled() {
    let found = references(Language::Swift, "let on = !Config.shared.isOn\n");
    assert_eq!(found, [at("Config", 1, 10)]);
}

// Pinned (tree-sitter.ts:6803-6834): a PHP class constant read references its class; an instance member does not.
#[test]
fn php_class_constant_read_references_its_class() {
    let source = "<?php\n$x = Foo::BAR;\n$y = $obj->prop;\n";
    assert_eq!(references(Language::Php, source), [at("Foo", 2, 5)]);
}

// Pinned (tree-sitter.ts:6827-6834): a C++ qualified name's namespace scope is no accepted receiver kind.
#[test]
fn cpp_namespace_scope_references_nothing() {
    let found = references(Language::Cpp, "void f() { int x = Color::Red; }\n");
    assert_eq!(found, Vec::<(String, u32, u32)>::new());
}

// Pinned (tree-sitter.ts:6780-6796): a Rust variant read, a prefixed read and a struct pattern reference the segment
// before the member where it is written; a call's callee and a lowercase member do not.
#[test]
fn rust_variant_paths_reference_their_enum() {
    let source = "fn f(m: Mode) {\n    let a = Mode::A;\n    let b = mode::Mode::B;\n    Mode::C(1);\n    let c = Foo::new();\n    match m { Mode::D { .. } => {} }\n}\n";
    let found = references(Language::Rust, source);
    assert_eq!(found, [at("Mode", 2, 12), at("Mode", 3, 18), at("Mode", 6, 14)]);
}

// Pinned (tree-sitter.ts:6793-6794): `Self::A` names the receiver type the language hook gives, and nothing without
// one.
#[test]
fn rust_self_path_takes_the_hook_receiver_type() {
    let source = "impl Mode {\n    fn g() { let a = Self::A; }\n}\n";
    assert_eq!(references_with(Language::Rust, Some("Mode"), source), [at("Mode", 2, 21)]);
    assert_eq!(
        references_with(Language::Rust, None, source),
        Vec::<(String, u32, u32)>::new()
    );
}

// Pinned (tree-sitter.ts:6755-6767): a Dart value-read selector references its capitalized receiver.
#[test]
fn dart_value_read_selector_references_its_receiver() {
    let source = "var c = Colors.red;\nvar d = obj.field;\n";
    assert_eq!(references(Language::Dart, source), [at("Colors", 1, 8)]);
}

// Pinned (tree-sitter.ts:396-398, 6747): languages outside the capitalized-type set reference nothing.
#[test]
fn typescript_member_read_references_nothing() {
    let found = references(Language::Typescript, "const x = Color.RED;\n");
    assert_eq!(found, Vec::<(String, u32, u32)>::new());
}
