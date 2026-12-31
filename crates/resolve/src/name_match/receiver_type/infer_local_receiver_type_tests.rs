// codechi:test rit
//! A Swift or Rust receiver's type from its declaration in the function around the call.

use super::infer_local_receiver_type::infer_local_receiver_type;
use crate::test_support::rust_project;
use crate::test_support::swift_project;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;

const FILE: &str = "struct Holder {
    let store = Store()
    func one() -> Bool {
        var heap = TopKHeap()
        return heap.sorted()
    }
    func two(_ p: ProjectType) -> Int { p.count() }
    func three() -> Bool { store.contains(1) }
    func four() {
        let heap = Other()
        heap = TopKHeap()
        heap.sorted()
    }
}
";

fn infer(receiver: &str, line: u32, language: Language) -> Option<String> {
    let ctx = swift_project(&[("Sources/A/H.swift", FILE)]);
    let r = uref(
        "c",
        "x.y",
        EdgeKind::Calls.into(),
        "Sources/A/H.swift",
        language,
        line,
    );
    infer_local_receiver_type(receiver, &r, &ctx)
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_local_or_a_parameter_of_the_calling_function() {
    assert_eq!(
        infer("heap", 5, Language::Swift).as_deref(),
        Some("TopKHeap")
    );
    assert_eq!(
        infer("p", 7, Language::Swift).as_deref(),
        Some("ProjectType")
    );
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn the_nearest_declaration_above_the_call_wins() {
    assert_eq!(
        infer("heap", 12, Language::Swift).as_deref(),
        Some("TopKHeap")
    );
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_property_outside_the_function_is_not_read_here() {
    assert_eq!(infer("store", 8, Language::Swift), None);
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn another_language_or_an_unknown_file_answers_nothing() {
    assert_eq!(infer("heap", 5, Language::Kotlin), None);
    let ctx = swift_project(&[("Sources/A/H.swift", FILE)]);
    let r = uref(
        "c",
        "x.y",
        EdgeKind::Calls.into(),
        "Sources/A/Gone.swift",
        Language::Swift,
        5,
    );
    assert_eq!(infer_local_receiver_type("heap", &r, &ctx), None);
}

/// Rust declarations: a constructed local (line 7), a `&mut` annotation (line 11), a typed parameter (line 14), and
/// a function (lines 17-19) that uses a local of another function. The constructed local is written `let heap= ...`
/// with no space before `=`: fork name-matcher.ts:20264 matches an unannotated binding only in that spelling.
const RUST: &str = "pub struct TopKHeap;
pub struct ProjectType;
impl TopKHeap {
    pub fn new() -> Self { TopKHeap }
}
pub fn built() -> usize {
    let heap= TopKHeap::new();
    heap.len()
}
pub fn annotated() -> usize {
    let heap: &mut TopKHeap = other();
    heap.len()
}
pub fn parameter(p: &ProjectType) -> usize {
    p.len()
}
pub fn elsewhere() -> usize {
    heap.len()
}
";

fn rust_infer(receiver: &str, line: u32) -> Option<String> {
    let ctx = rust_project(&[("src/lib.rs", RUST)]);
    let r = uref(
        "c",
        "x.y",
        EdgeKind::Calls.into(),
        "src/lib.rs",
        Language::Rust,
        line,
    );
    infer_local_receiver_type(receiver, &r, &ctx)
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_rust_a_constructed_local_gives_its_type() {
    // fork name-matcher.ts:20264: `let heap= TopKHeap::new()`, the spelling the unannotated pattern reads.
    assert_eq!(rust_infer("heap", 8).as_deref(), Some("TopKHeap"));
}

/// The constructed local written with a space before `=`, as `let heap = TopKHeap::new();`.
const SPACED: &str = "pub struct TopKHeap;
impl TopKHeap {
    pub fn new() -> Self { TopKHeap }
}
pub fn spaced() -> usize {
    let heap = TopKHeap::new();
    heap.len()
}
";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_rust_a_constructed_local_written_with_a_space_before_equals_gives_no_type() {
    // Control, fork name-matcher.ts:20264: the unannotated pattern has no `\s*` before `=`, so this spelling is no
    // evidence for the shared inferrer. The whole resolver may still resolve the call through the typed-receiver
    // reader; only the inferrer's answer is asserted here.
    let ctx = rust_project(&[("src/lib.rs", SPACED)]);
    let r = uref(
        "c",
        "x.y",
        EdgeKind::Calls.into(),
        "src/lib.rs",
        Language::Rust,
        7,
    );
    assert_eq!(infer_local_receiver_type("heap", &r, &ctx), None);
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_rust_a_reference_annotation_gives_its_type() {
    // fork name-matcher.ts:20268: `heap: &mut TopKHeap`, the annotation of a binding whose value is no type.
    assert_eq!(rust_infer("heap", 12).as_deref(), Some("TopKHeap"));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_rust_a_typed_parameter_gives_its_type() {
    // fork name-matcher.ts:20268: `p: &ProjectType`, a parameter of the calling function.
    assert_eq!(rust_infer("p", 15).as_deref(), Some("ProjectType"));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_rust_a_declaration_in_another_function_is_not_read() {
    // Control: a local of `built` cannot type `heap` in `elsewhere`; the scan is bounded to the enclosing function.
    assert_eq!(rust_infer("heap", 18), None);
}

fn objc_infer(source: &str, receiver: &str, line: u32, start: u32) -> Option<String> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("A.m", source);
    ctx.add_node(node("method", NodeKind::Method, "read", "A::read", "A.m", Language::Objc, start));
    let r = uref("method", "x.y", EdgeKind::Calls.into(), "A.m", Language::Objc, line);
    infer_local_receiver_type(receiver, &r, &ctx)
}

// fork src/resolution/name-matcher.ts:22823,22825: Objective-C declaration and parameter patterns.
macro_rules! objc_case {
    ($name:ident, $source:expr, $receiver:expr, $expected:expr) => {
        #[test]
        fn $name() {
            assert_eq!(objc_infer($source, $receiver, 3, 1).as_deref(), $expected);
        }
    };
}

objc_case!(zut_objc_local, "- (void)read {\nFMResultSet *rs = [self query];\n[rs next];\n}", "rs", Some("FMResultSet"));
objc_case!(zut_objc_nullable_local, "- (void)read {\nNSString * _Nullable name;\n[name length];\n}", "name", Some("NSString"));
objc_case!(zut_objc_block_parameter, "- (void)read {\n^(FMResultSet *rs) {\n[rs next];\n};\n}", "rs", Some("FMResultSet"));
objc_case!(zut_objc_macro_generic_local, "- (void)read {\nOFArray OF_GENERIC(OFString *) *names;\n[names mutableCopy];\n}", "names", Some("OFArray"));
objc_case!(zut_objc_angle_generic_local, "- (void)read {\nNSArray<NSString *> *items;\n[items count];\n}", "items", Some("NSArray"));
objc_case!(zut_objc_nullable_parameter, "- (void)read:(nullable FMResultSet *)rs {\n\n[rs next];\n}", "rs", Some("FMResultSet"));
objc_case!(zut_objc_macro_generic_parameter, "- (void)read:(OFArray OF_GENERIC(OFNumber *) *)arcs {\n\n[arcs mutableCopy];\n}", "arcs", Some("OFArray"));
objc_case!(zut_objc_id_parameter, "- (void)read:(id)arcs {\n\n[arcs mutableCopy];\n}", "arcs", None);
objc_case!(zut_objc_function_declaration_is_not_local, "- (void)read {\nFoo *rs(void);\n[rs next];\n}", "rs", None);
objc_case!(zut_objc_nearest_declaration, "- (void)read {\nFoo *rs;\nBar *rs; [rs next];\n}", "rs", Some("Bar"));

#[test]
fn zut_objc_declaration_outside_enclosing_method_is_not_read() {
    assert_eq!(objc_infer("- (void)first {\nFoo *rs;\n}\n- (void)second {\n[rs next];\n}", "rs", 5, 4), None);
}

// Fork name-matcher.ts:23503-23521, :22885-22891: a PHP `this->prop` receiver is typed by the property's declaration
// below the calling method, never by a same-named local; a plain PHP local by the local patterns in its function.
#[test]
fn zut_php_property_and_local_receivers() {
    let source = "<?php\nclass A {\n    function check() {\n        $validator = new Wrong();\n        $this->validator->go();\n        $lg = new \\App\\Logger();\n        $lg->log();\n    }\n    public function __construct(private readonly Validator $validator) {}\n}\n";
    let mut ctx = MemoryContext::default();
    ctx.add_file("A.php", source);
    let mut check = node("check", NodeKind::Method, "check", "A::check", "A.php", Language::Php, 3);
    check.end_line = 8;
    ctx.add_node(check);
    for (receiver, line, expected) in [("this->validator", 5, Some("Validator")), ("lg", 7, Some("\\App\\Logger"))] {
        let r = uref("check", "x.y", EdgeKind::Calls.into(), "A.php", Language::Php, line);
        assert_eq!(infer_local_receiver_type(receiver, &r, &ctx).as_deref(), expected, "{receiver}");
    }
}
