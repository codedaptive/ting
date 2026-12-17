// codechi:test rit
//! Test-only decision rows of the pinned flushFnRefCandidates (f2b04c92 src/extraction/tree-sitter.ts:1182-1287) that
//! the earlier function-reference tests reached only through method-wide spans: the class-name gate outside Python,
//! the import-name gate with its simple and qualified forms, the C++ file-scope exemption from address-of-only, the
//! PHP string-callable gate skip, per-function first-use deduplication, and the Go per-scope keys
//! (goScopedFnRefScopes, function-ref.ts:1003-1036, with goFnRefSite 911-919 and goLocalBindings 930-989).

use super::native_fixture::Native;
use super::observe::extract_checked;
use crate::tree_sitter::ExtractorContext;
use crate::tree_sitter::ImportHookOutcome;
use crate::tree_sitter::ImportInfo;
use crate::tree_sitter::LanguageHooks;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::ReferenceKind;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

/// Function-value references emitted from the single node named `owner` (`""` for the file), with line and column.
fn fn_refs_in<'a>(result: &'a ExtractionResult, owner: &str) -> Vec<(&'a str, u32, u32)> {
    let ids: Vec<&str> = match owner {
        "" => vec![result.nodes[0].id.as_str()],
        _ => result.nodes.iter().filter(|n| n.name == owner).map(|n| n.id.as_str()).collect(),
    };
    assert_eq!(ids.len(), 1, "{owner} must be extracted exactly once before its references are read");
    result
        .unresolved_references
        .iter()
        .filter(|r| ids.contains(&r.from_node_id.as_str()) && r.reference_kind == ReferenceKind::FunctionRef)
        .map(|r| (r.reference_name.as_str(), r.line, r.column))
        .collect()
}

/// The column of the first `needle` on 1-based `line` of `source`.
fn column(source: &str, line: usize, needle: &str) -> u32 {
    let text = source.lines().nth(line - 1).expect("the line exists");
    text.find(needle).expect("the needle is on the line") as u32
}

/// A TS import hook whose module is `./h` and which leaves the module reference to the walker.
struct TsImport;
impl LanguageHooks for TsImport {
    fn extract_import(&self, _node: Node, _statement_source: &WalkSource<'_>, _ctx: &mut ExtractorContext) -> ImportHookOutcome {
        ImportHookOutcome::Handled(ImportInfo {
            module_name: "./h".into(),
            signature: "import".into(),
            handled_refs: false,
        })
    }
}

/// The pinned C include hook (languages/c-cpp.ts:473-488): a quoted include's module is the path between the quotes.
/// A C function is named by its declarator (extractName 128-151).
struct CInclude;
impl LanguageHooks for CInclude {
    fn extract_import(&self, node: Node, statement_source: &WalkSource<'_>, _ctx: &mut ExtractorContext) -> ImportHookOutcome {
        let path = node.child_by_field_name("path").and_then(|p| p.named_child(0));
        match path.filter(|p| p.kind() == "string_content") {
            Some(content) => ImportHookOutcome::Handled(ImportInfo {
                module_name: statement_source.node_text(content).to_string(),
                signature: statement_source.node_text(node).trim().to_string(),
                handled_refs: false,
            }),
            None => ImportHookOutcome::Declined,
        }
    }

    fn resolve_name(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        if node.kind() != "function_definition" {
            return None;
        }
        let name = node.child_by_field_name("declarator")?.child_by_field_name("declarator")?;
        Some(source.node_text(name).to_string())
    }
}

fn ts(hooks: Box<dyn LanguageHooks>) -> Native {
    Native {
        functions: &["function_declaration"],
        classes: &["class_declaration"],
        imports: &["import_statement"],
        hooks,
        ..Native::bound("typescript", Language::Typescript)
    }
}

fn c_family(grammar_id: &'static str, language: Language) -> Native {
    Native {
        functions: &["function_definition"],
        imports: &["preproc_include"],
        hooks: Box::new(CInclude),
        ..Native::bound(grammar_id, language)
    }
}

fn go() -> Native {
    Native {
        functions: &["function_declaration"],
        ..Native::bound("go", Language::Go)
    }
}

// Pinned (flushFnRefCandidates 1191-1201): outside Python a same-file CLASS name is not in the gate, so a TS class
// passed as a value is dropped.
#[test]
fn guard_recovery_u3_fn_ref_ts_class_value_is_not_in_the_gate() {
    let result = extract_checked("src/test.ts", "class Handler {}\nfunction run() { register(Handler); }\n", &ts(Box::new(())));
    assert_eq!(fn_refs_in(&result, "run"), Vec::<(&str, u32, u32)>::new());
}

// Pinned (flushFnRefCandidates 1215-1223, SIMPLE_NAME 1210): an import binding is an `imports` reference whose simple
// name passes the gate, so an imported function passed as a value is kept without a same-file definition.
#[test]
fn guard_recovery_u3_fn_ref_imported_binding_passes_the_gate() {
    let source = "import { handler } from './h';\nfunction run() { register(handler); }\n";
    let result = extract_checked("src/test.ts", source, &ts(Box::new(TsImport)));
    assert_eq!(fn_refs_in(&result, "run"), [("handler", 2, column(source, 2, "handler"))]);
}

// Pinned (flushFnRefCandidates 1214-1222, QUALIFIED_IMPORT): a dotted import reference contributes its last segment,
// so `import pkg.handler` lets a bare `handler` value through.
#[test]
fn guard_recovery_u3_fn_ref_dotted_import_contributes_its_last_segment() {
    let source = "import pkg.handler\n\n\ndef run():\n    register(handler)\n";
    let native = Native {
        functions: &["function_definition"],
        imports: &["import_statement"],
        calls: &["call"],
        ..Native::bound("python", Language::Python)
    };
    let result = extract_checked("src/test.py", source, &native);
    assert_eq!(fn_refs_in(&result, "run"), [("handler", 5, column(source, 5, "handler"))]);
}

// Pinned (flushFnRefCandidates 1214 QUALIFIED_IMPORT `^[A-Za-z_$][A-Za-z0-9_$.\\]*[.\\]([A-Za-z_$][A-Za-z0-9_$]*)$`):
// only the FIRST and LAST segments must be names; a middle run may hold digits and dots in any order. An include of
// `codec.2.h` matches with last segment `h`, so a bare `h` value passes the gate.
#[test]
fn recovery_u3_fn_ref_qualified_import_with_a_digit_segment_contributes_its_last_segment() {
    let source = "#include \"codec.2.h\"\nvoid run(void) { attach(h); }\n";
    let result = extract_checked("src/test.c", source, &c_family("c", Language::C));
    assert_eq!(fn_refs_in(&result, "run"), [("h", 2, column(source, 2, "h)"))]);
}

// Pinned (flushFnRefCandidates 1214 QUALIFIED_IMPORT): an include of `codec.h` contributes `h` as well; the control for
// the digit-segment case above.
#[test]
fn guard_recovery_u3_fn_ref_qualified_include_contributes_its_last_segment() {
    let source = "#include \"codec.h\"\nvoid run(void) { attach(h); }\n";
    let result = extract_checked("src/test.c", source, &c_family("c", Language::C));
    assert_eq!(fn_refs_in(&result, "run"), [("h", 2, column(source, 2, "h)"))]);
}

// Pinned (flushFnRefCandidates 1231-1243 addressOfOnly, 1259-1260 ungatedModes): a C++ bare name in a FILE-scope
// initializer list is exempt from address-of-only and from the gate, so an undefined `cb` is kept.
#[test]
fn guard_recovery_u3_fn_ref_cpp_file_scope_initializer_list_keeps_a_bare_name() {
    let source = "void cb();\nOps ops = { cb };\n";
    let result = extract_checked("src/test.cpp", source, &c_family("cpp", Language::Cpp));
    assert_eq!(fn_refs_in(&result, ""), [("cb", 2, column(source, 2, "cb"))]);
}

// Pinned (flushFnRefCandidates 1231-1243): a C++ file-scope variable initializer is no initializer table, so the bare
// `auto p = cb` is dropped and only the explicit `&cb` is kept.
#[test]
fn guard_recovery_u3_fn_ref_cpp_file_scope_variable_initializer_needs_an_address_of() {
    let source = "void cb() {}\nauto p = cb;\nauto q = &cb;\n";
    let result = extract_checked("src/test.cpp", source, &c_family("cpp", Language::Cpp));
    assert_eq!(fn_refs_in(&result, ""), [("cb", 3, column(source, 3, "cb"))]);
}

// Pinned (flushFnRefCandidates 1259-1262, `c.skipGate`): a PHP string in a core higher-order function's callable slot
// skips the gate, so `usort($a, 'compare')` keeps `compare` with no definition in the file.
#[test]
fn guard_recovery_u3_fn_ref_php_string_callable_skips_the_gate() {
    let native = Native {
        functions: &["function_definition"],
        calls: &["function_call_expression"],
        ..Native::bound("php", Language::Php)
    };
    let result = extract_checked("src/test.php", "<?php\nfunction run() { usort($a, 'compare'); }\n", &native);
    let names: Vec<&str> = fn_refs_in(&result, "run").into_iter().map(|(name, _, _)| name).collect();
    assert_eq!(names, ["compare"]);
}

// Pinned (flushFnRefCandidates 1274-1280, key `${fromNodeId}|${name}`): deduplication is per function, so the same
// callback passed in two functions is one reference in each.
#[test]
fn guard_recovery_u3_fn_ref_first_use_deduplication_is_per_function() {
    let source = "function a() { register(callback); }\nfunction b() { register(callback); }\nfunction callback() {}\n";
    let result = extract_checked("src/test.ts", source, &ts(Box::new(())));
    assert_eq!(fn_refs_in(&result, "a"), [("callback", 1, column(source, 1, "callback"))]);
    assert_eq!(fn_refs_in(&result, "b"), [("callback", 2, column(source, 2, "callback"))]);
}

// Pinned (flushFnRefCandidates 1273-1277; goLocalBindings 975-985 drops a name the unit's own parameters bind): a Go
// name bound by the function's own parameter covers the whole body, so uses in two scopes are one reference.
#[test]
fn guard_recovery_u3_fn_ref_go_parameter_bound_name_is_one_reference_across_scopes() {
    let source = "package p\n\nfunc run(callback func()) {\n\tif ok {\n\t\tregister(callback)\n\t}\n\tregister(callback)\n}\n\nfunc callback() {}\n";
    let result = extract_checked("src/test.go", source, &go());
    assert_eq!(fn_refs_in(&result, "run"), [("callback", 5, column(source, 5, "callback"))]);
}

// Pinned (flushFnRefCandidates 1273-1280; goFnRefSite 911-919 keys by the innermost scope): a Go function that binds
// the name with `:=` gets one reference per scope, and two uses in the same block share one.
#[test]
fn guard_recovery_u3_fn_ref_go_local_bound_name_in_one_scope_is_one_reference() {
    let source = "package p\n\nfunc run() {\n\tcallback := other\n\tregister(callback)\n\tregister(callback)\n}\n\nfunc callback() {}\n";
    let result = extract_checked("src/test.go", source, &go());
    assert_eq!(fn_refs_in(&result, "run"), [("callback", 5, column(source, 5, "callback"))]);
}

// Pinned (goFnRefSite 911-919: with no enclosing function the unit is the outermost func literal; flushFnRefCandidates
// 1273-1280): a file-scope `var h = func() {…}` that binds the name keeps one reference per scope, so the inner block's
// use and the literal body's use are both kept, owned by the file.
#[test]
fn guard_recovery_u3_fn_ref_go_file_scope_func_literal_keys_each_scope() {
    let source = "package p\n\nvar h = func() {\n\t{\n\t\tcallback := other\n\t\tregister(callback)\n\t}\n\tregister(callback)\n}\n\nfunc callback() {}\n";
    let result = extract_checked("src/test.go", source, &go());
    assert_eq!(
        fn_refs_in(&result, ""),
        [
            ("callback", 6, column(source, 6, "callback)")),
            ("callback", 8, column(source, 8, "callback")),
        ]
    );
}

// Pinned (flushFnRefCandidates 1217: only `imports` references feed the gate): a name the function also CALLS is a
// `calls` reference, which opens nothing, so an undefined `other` passed as a value is dropped.
#[test]
fn guard_recovery_u3_fn_ref_call_reference_name_does_not_open_the_gate() {
    let result = extract_checked("src/test.ts", "function run() { other(); register(other); }\n", &ts(Box::new(())));
    assert_eq!(fn_refs_in(&result, "run"), Vec::<(&str, u32, u32)>::new());
}
