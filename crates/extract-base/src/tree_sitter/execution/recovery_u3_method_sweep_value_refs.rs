// codechi:test rit
//! Test-only decision rows of the pinned flushValueRefs (f2b04c92 src/extraction/tree-sitter.ts:1338-1493) that the
//! earlier value-reference tests reached only through method-wide spans: the language and generated-file gates, the
//! per-grammar declarator census that prunes a shadowed target, the reader node types, the Dart body-sibling pull-in
//! and the 20,000-node reader bound. Each fixture parses natively; a test hook makes each file-scope declarator a
//! `constant` node, so the target set is the one the pinned language extractors give flushValueRefs, and the pass under
//! test is the walker's own.

use super::native_fixture::Native;
use super::observe::extract_checked;
use crate::tree_sitter::ExtractorContext;
use crate::tree_sitter::LanguageHooks;
use crate::tree_sitter::NodeExtra;
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::NodeKind;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

/// Makes each file-scope `declarator` a `constant` named by `name_of`, names a C-family function by its declarator,
/// and finds a Dart body as the signature's next sibling (languages/dart.ts resolveBody 633-646).
struct FileValues {
    declarator: &'static str,
    name_of: fn(Node) -> Option<Node>,
}

impl LanguageHooks for FileValues {
    fn visit_node(&self, node: Node, ctx: &mut ExtractorContext) -> bool {
        let at_file = ctx.node_stack.last().is_some_and(|p| p.starts_with("file:"));
        if node.kind() != self.declarator || !at_file {
            return false;
        }
        let Some(name) = (self.name_of)(node) else {
            return false;
        };
        let name = ctx.walk_source().node_text(name).to_string();
        ctx.create_node(NodeKind::Constant, &name, node, NodeExtra::default());
        true
    }

    fn resolve_name(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        if node.kind() != "function_definition" {
            return None;
        }
        let name = node.child_by_field_name("declarator")?.child_by_field_name("declarator")?;
        Some(source.node_text(name).to_string())
    }

    fn resolve_body<'a>(&self, node: Node<'a>, _field: &str) -> Option<Node<'a>> {
        if !matches!(node.kind(), "function_signature" | "method_signature") {
            return None;
        }
        node.next_named_sibling().filter(|n| n.kind() == "function_body")
    }
}

fn by_name(n: Node) -> Option<Node> {
    n.child_by_field_name("name")
}
fn by_left(n: Node) -> Option<Node> {
    n.child_by_field_name("left")
}
fn by_pattern(n: Node) -> Option<Node> {
    n.child_by_field_name("pattern")
}
fn by_declarator(n: Node) -> Option<Node> {
    n.child_by_field_name("declarator")
}
fn first_named(n: Node) -> Option<Node> {
    n.named_child(0)
}
/// Kotlin `val X = …`: property_declaration > variable_declaration > simple_identifier.
fn kotlin_property(n: Node) -> Option<Node> {
    let mut cursor = n.walk();
    let declaration = n.named_children(&mut cursor).find(|c| c.kind() == "variable_declaration")?;
    declaration.named_child(0)
}
/// Swift `let X = …`: property_declaration > name: pattern > simple_identifier.
fn swift_property(n: Node) -> Option<Node> {
    n.child_by_field_name("name")?.named_child(0)
}

fn native(
    grammar_id: &'static str,
    language: Language,
    functions: &'static [&'static str],
    declarator: &'static str,
    name_of: fn(Node) -> Option<Node>,
) -> Native {
    Native {
        functions,
        hooks: Box::new(FileValues { declarator, name_of }),
        ..Native::bound(grammar_id, language)
    }
}

/// Each value-read edge as (reader name, target name, target start line), in emission order.
fn value_reads(result: &ExtractionResult) -> Vec<(&str, &str, u32)> {
    let node = |id: &str| {
        result
            .nodes
            .iter()
            .find(|n| n.id == id)
            .expect("a value-read edge joins two extracted nodes")
    };
    result
        .edges
        .iter()
        .filter(|e| {
            e.kind == EdgeKind::References
                && e.metadata
                    .as_ref()
                    .is_some_and(|m| m.get("valueRef") == Some(&serde_json::Value::Bool(true)))
        })
        .map(|e| {
            let target = node(e.target.as_str());
            (node(e.source.as_str()).name.as_str(), target.name.as_str(), target.start_line)
        })
        .collect()
}

const DART_METHOD: &str = "const LIMIT = 3;\nclass C {\n  void run() {\n    print(LIMIT);\n  }\n}\n";

// Pinned (flushValueRefs 1443-1455): Dart stores a method's reader scope as its `method_signature`, whose body is the
// signature's NEXT sibling, so the pass pulls the `function_body` in and the method's read of the file constant links.
// The scope node is the method_signature itself (captureValueRefScope 1326 keeps the node object). Its only child,
// a `function_signature`, spans the same bytes, and that child has no next sibling, so a pass that finds the scope by
// its byte range lands on the child and never sees the body.
#[test]
fn recovery_u3_value_read_in_a_dart_method_body_links_the_file_constant() {
    let result = extract_checked(
        "src/test.dart",
        DART_METHOD,
        &Native {
            classes: &["class_definition"],
            methods: &["method_signature"],
            calls: &[],
            hooks: Box::new(FileValues { declarator: "static_final_declaration", name_of: first_named }),
            ..Native::bound("dart", Language::Dart)
        },
    );
    assert_eq!(value_reads(&result), [("run", "LIMIT", 1)]);
}

// Pinned (flushValueRefs 1443-1455): a top-level Dart function's reader scope is its `function_signature`; the body
// sibling is pulled in, so the function's read links.
#[test]
fn guard_recovery_u3_value_read_in_a_dart_function_body_links_the_file_constant() {
    let source = "const LIMIT = 3;\nvoid run() {\n  print(LIMIT);\n}\n";
    let result = extract_checked(
        "src/test.dart",
        source,
        &Native {
            calls: &[],
            ..native("dart", Language::Dart, &["function_signature"], "static_final_declaration", first_named)
        },
    );
    assert_eq!(value_reads(&result), [("run", "LIMIT", 1)]);
}

// Pinned (flushValueRefs census 1405-1411, `initialized_variable_definition`): a Dart local `final LIMIT` is a second
// declarator of the name, so the file constant is pruned and neither function's read links.
#[test]
fn guard_recovery_u3_dart_local_final_prunes_the_shadowed_constant() {
    let source = "const LIMIT = 3;\nvoid run() {\n  final LIMIT = 4;\n  print(LIMIT);\n}\nvoid other() {\n  print(LIMIT);\n}\n";
    let result = extract_checked(
        "src/test.dart",
        source,
        &Native {
            calls: &[],
            ..native("dart", Language::Dart, &["function_signature"], "static_final_declaration", first_named)
        },
    );
    assert_eq!(value_reads(&result), Vec::<(&str, &str, u32)>::new());
}

const C_READ: &str = "const int LIMIT = 3;\nint f(void) { return LIMIT; }\n";

// Pinned (VALUE_REF_LANGS 829, flushValueRefs 1345): C is a value-reference language, so a function's read of a file
// constant links.
#[test]
fn guard_recovery_u3_value_read_links_in_c() {
    let result = extract_checked(
        "src/test.c",
        C_READ,
        &native("c", Language::C, &["function_definition"], "init_declarator", by_declarator),
    );
    assert_eq!(value_reads(&result), [("f", "LIMIT", 1)]);
}

// Pinned (VALUE_REF_LANGS 829, flushValueRefs 1345): C++ is not in the language set, so the same read links nothing.
#[test]
fn guard_recovery_u3_value_read_links_nothing_in_cpp() {
    let result = extract_checked(
        "src/test.cpp",
        C_READ,
        &native("cpp", Language::Cpp, &["function_definition"], "init_declarator", by_declarator),
    );
    assert_eq!(value_reads(&result), Vec::<(&str, &str, u32)>::new());
}

// Pinned (flushValueRefs census 1396-1398, `init_declarator`): a C local `int LIMIT` shadows the file constant, which is
// pruned for every reader.
#[test]
fn guard_recovery_u3_c_local_declarator_prunes_the_shadowed_constant() {
    let source = "const int LIMIT = 3;\nint f(void) { int LIMIT = 4; return LIMIT; }\nint g(void) { return LIMIT; }\n";
    let result = extract_checked(
        "src/test.c",
        source,
        &native("c", Language::C, &["function_definition"], "init_declarator", by_declarator),
    );
    assert_eq!(value_reads(&result), Vec::<(&str, &str, u32)>::new());
}

// Pinned (flushValueRefs 1346, isGeneratedFile `.pb.go`): a generated file links no value read; the same source under
// a plain name links (the Go test below).
#[test]
fn guard_recovery_u3_value_read_in_a_generated_file_links_nothing() {
    let result = extract_checked(
        "src/test.pb.go",
        "package p\n\nconst Limit = 3\n\nfunc g() int { return Limit }\n",
        &native("go", Language::Go, &["function_declaration"], "const_spec", by_name),
    );
    assert_eq!(value_reads(&result), Vec::<(&str, &str, u32)>::new());
}

// Pinned (flushValueRefs census 1380-1382 `const_spec`, 1388-1395 `short_var_declaration`): a Go file constant is read
// by a function, but a local `Limit :=` elsewhere prunes it.
#[test]
fn guard_recovery_u3_go_constant_links_until_a_short_var_shadows_it() {
    let go = || native("go", Language::Go, &["function_declaration"], "const_spec", by_name);
    let read = extract_checked("src/test.go", "package p\n\nconst Limit = 3\n\nfunc g() int { return Limit }\n", &go());
    assert_eq!(value_reads(&read), [("g", "Limit", 3)]);
    let shadowed = extract_checked(
        "src/test.go",
        "package p\n\nconst Limit = 3\n\nfunc f() int {\n\tLimit := 4\n\treturn Limit\n}\n\nfunc g() int { return Limit }\n",
        &go(),
    );
    assert_eq!(value_reads(&shadowed), Vec::<(&str, &str, u32)>::new());
}

// Pinned (flushValueRefs census 1384-1395, `const_item` and `let_declaration`): a Rust `const` is read by a function,
// but a local `let LIMIT` elsewhere prunes it.
#[test]
fn guard_recovery_u3_rust_const_links_until_a_let_shadows_it() {
    let rust = || native("rust", Language::Rust, &["function_item"], "const_item", by_name);
    let read = extract_checked("src/test.rs", "const LIMIT: u32 = 3;\nfn g() -> u32 { LIMIT }\n", &rust());
    assert_eq!(value_reads(&read), [("g", "LIMIT", 1)]);
    let shadowed = extract_checked(
        "src/test.rs",
        "const LIMIT: u32 = 3;\nfn f() -> u32 { let LIMIT = 4; LIMIT }\nfn g() -> u32 { LIMIT }\n",
        &rust(),
    );
    assert_eq!(value_reads(&shadowed), Vec::<(&str, &str, u32)>::new());
}

// Pinned (flushValueRefs census 1388-1395 `assignment`, prune rule 1437): a Python local `LIMIT = 2` makes one more
// declarator than file-scope nodes, so the module constant is pruned for every reader.
#[test]
fn guard_recovery_u3_python_local_assignment_prunes_the_shadowed_constant() {
    let source = "LIMIT = 1\n\n\ndef f():\n    LIMIT = 2\n    return LIMIT\n\n\ndef g():\n    return LIMIT\n";
    let result = extract_checked(
        "src/test.py",
        source,
        &native("python", Language::Python, &["function_definition"], "assignment", by_left),
    );
    assert_eq!(value_reads(&result), Vec::<(&str, &str, u32)>::new());
}

// Pinned (flushValueRefs prune rule 1437, captureValueRefScope 1316-1322): a conditional module-level definition
// (`try: LIMIT = 1` / `except: LIMIT = 2`) makes two declarators and two file-scope nodes, so it is kept; the reader
// links the last node of the name, the one the target map holds.
#[test]
fn guard_recovery_u3_python_conditional_definition_is_kept_and_links_the_last_node() {
    let source = "try:\n    LIMIT = 1\nexcept ImportError:\n    LIMIT = 2\n\n\ndef f():\n    return LIMIT\n";
    let result = extract_checked(
        "src/test.py",
        source,
        &native("python", Language::Python, &["function_definition"], "assignment", by_left),
    );
    assert_eq!(value_reads(&result), [("f", "LIMIT", 4)]);
}

// Pinned (flushValueRefs census 1399-1404, `val_definition`): a Scala local `val LIMIT` shadows the top-level value,
// which is pruned for every reader.
#[test]
fn guard_recovery_u3_scala_local_val_prunes_the_shadowed_value() {
    let scala = || native("scala", Language::Scala, &["function_definition"], "val_definition", by_pattern);
    let read = extract_checked("src/test.scala", "val LIMIT = 3\ndef g() = LIMIT\n", &scala());
    assert_eq!(value_reads(&read), [("g", "LIMIT", 1)]);
    let shadowed = extract_checked(
        "src/test.scala",
        "val LIMIT = 3\ndef f() = { val LIMIT = 4; LIMIT }\ndef g() = LIMIT\n",
        &scala(),
    );
    assert_eq!(value_reads(&shadowed), Vec::<(&str, &str, u32)>::new());
}

// Pinned (flushValueRefs reader types 1459-1471, `simple_identifier`): a Kotlin read is a simple_identifier, so an
// expression-bodied function's read of the top-level value links.
#[test]
fn guard_recovery_u3_kotlin_simple_identifier_read_links_the_value() {
    let result = extract_checked(
        "src/test.kt",
        "val LIMIT = 3\nfun f() = LIMIT\n",
        &native("kotlin", Language::Kotlin, &["function_declaration"], "property_declaration", kotlin_property),
    );
    assert_eq!(value_reads(&result), [("f", "LIMIT", 1)]);
}

// Pinned (flushValueRefs census 1417-1430, Kotlin `variable_declaration` shape): a Kotlin local `val LIMIT` shadows the
// top-level value, which is pruned for every reader.
#[test]
fn guard_recovery_u3_kotlin_local_val_prunes_the_shadowed_value() {
    let result = extract_checked(
        "src/test.kt",
        "val LIMIT = 3\nfun f(): Int { val LIMIT = 4; return LIMIT }\nfun g() = LIMIT\n",
        &native("kotlin", Language::Kotlin, &["function_declaration"], "property_declaration", kotlin_property),
    );
    assert_eq!(value_reads(&result), Vec::<(&str, &str, u32)>::new());
}

// Pinned (flushValueRefs census 1417-1430, Swift `pattern` shape through firstSimpleIdentifier): a Swift local
// `let LIMIT` shadows the top-level constant, which is pruned for every reader.
#[test]
fn guard_recovery_u3_swift_local_let_prunes_the_shadowed_constant() {
    let swift = || native("swift", Language::Swift, &["function_declaration"], "property_declaration", swift_property);
    let read = extract_checked("src/test.swift", "let LIMIT = 3\nfunc g() -> Int { return LIMIT }\n", &swift());
    assert_eq!(value_reads(&read), [("g", "LIMIT", 1)]);
    let shadowed = extract_checked(
        "src/test.swift",
        "let LIMIT = 3\nfunc f() -> Int { let LIMIT = 4; return LIMIT }\nfunc g() -> Int { return LIMIT }\n",
        &swift(),
    );
    assert_eq!(value_reads(&shadowed), Vec::<(&str, &str, u32)>::new());
}

// Pinned (flushValueRefs reader types 1459-1471, `constant`): a Ruby constant read is a `constant` node, so a method's
// read of a file constant links.
#[test]
fn guard_recovery_u3_ruby_constant_read_links_the_constant() {
    let result = extract_checked(
        "src/test.rb",
        "LIMIT = 3\ndef f\n  LIMIT\nend\n",
        &native("ruby", Language::Ruby, &["method"], "assignment", by_left),
    );
    assert_eq!(value_reads(&result), [("f", "LIMIT", 1)]);
}

// Pinned (flushValueRefs reader types 1459-1471, `name`): a PHP constant read is a `name` node, so a function's read of
// a file constant links.
#[test]
fn guard_recovery_u3_php_name_read_links_the_constant() {
    let result = extract_checked(
        "src/test.php",
        "<?php\nconst LIMIT = 3;\nfunction f() { return LIMIT; }\n",
        &native("php", Language::Php, &["function_definition"], "const_element", first_named),
    );
    assert_eq!(value_reads(&result), [("f", "LIMIT", 2)]);
}

// Pinned (MAX_VALUE_REF_NODES 830, reader scan bound 1457): each reader scan visits at most 20,000 nodes, last child
// first, so a read at the start of a body past the bound links nothing while the same read in a short body links.
#[test]
fn guard_recovery_u3_value_read_past_the_reader_node_bound_links_nothing() {
    let ts = || Native {
        functions: &["function_declaration"],
        variables: &["lexical_declaration"],
        ..Native::bound("typescript", Language::Typescript)
    };
    let body = |fillers: usize| format!("function run() {{ use(TOKEN);{} }}\nconst TOKEN = 1;\n", " x;".repeat(fillers));
    let short = extract_checked("src/test.ts", &body(100), &ts());
    assert_eq!(value_reads(&short), [("run", "TOKEN", 2)]);
    let long = extract_checked("src/test.ts", &body(10_000), &ts());
    assert_eq!(value_reads(&long), Vec::<(&str, &str, u32)>::new());
}

// Pinned (flushValueRefs census 1388-1395, the non-identifier `left` branch): a Python local tuple assignment
// `a, LIMIT = 1, 2` declares each name in its pattern, so the module constant is pruned.
#[test]
fn guard_recovery_u3_python_local_tuple_assignment_prunes_the_shadowed_constant() {
    let source = "LIMIT = 1\n\n\ndef f():\n    a, LIMIT = 1, 2\n    return LIMIT\n\n\ndef g():\n    return LIMIT\n";
    let result = extract_checked(
        "src/test.py",
        source,
        &native("python", Language::Python, &["function_definition"], "assignment", by_left),
    );
    assert_eq!(value_reads(&result), Vec::<(&str, &str, u32)>::new());
}

// Pinned (MAX_VALUE_REF_NODES 830, census bound 1375): the declarator census visits at most 20,000 nodes from the root,
// last child first, so a shadowing local in the first function is missed when a large function sits between it and
// the end of the file: the constant is kept. The reader scan (1457-1478) then links every identifier of the name in a
// scope's subtree, the local's own declarator in `f` included, skipping only the scope's own id and name, so `f` links
// too, before `g` in scope order. With a small function between them the shadow is counted and the constant is pruned.
#[test]
fn guard_recovery_u3_value_census_past_the_node_bound_misses_a_shadow() {
    let ts = || Native {
        functions: &["function_declaration"],
        variables: &["lexical_declaration"],
        ..Native::bound("typescript", Language::Typescript)
    };
    let file = |fillers: usize| {
        format!(
            "function f() {{ const TOKEN = 2; }}\nfunction big() {{{} }}\nfunction g() {{ use(TOKEN); }}\nconst TOKEN = 1;\n",
            " x;".repeat(fillers)
        )
    };
    let counted = extract_checked("src/test.ts", &file(3), &ts());
    assert_eq!(value_reads(&counted), Vec::<(&str, &str, u32)>::new());
    let missed = extract_checked("src/test.ts", &file(10_000), &ts());
    assert_eq!(value_reads(&missed), [("f", "TOKEN", 4), ("g", "TOKEN", 4)]);
}
