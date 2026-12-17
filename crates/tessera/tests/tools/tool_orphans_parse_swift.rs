// codechi:test rit
use std::collections::BTreeSet;

use ::tool_orphans::parse::parse_swift;

#[test]
fn rit_test_attribute_marks_a_function() {
    let parsed = parse_swift("@Test func smoke() {}\n").unwrap();
    let decl = parsed.decls_at(0, Some(0), "smoke")[0];
    assert!(decl.test);
    assert!(!decl.main);
}

#[test]
fn rit_main_attribute_marks_a_type() {
    let parsed = parse_swift("@main struct App {}\n").unwrap();
    let decl = parsed.decls_at(0, Some(0), "App")[0];
    assert!(decl.main);
    assert!(!decl.test);
    assert_eq!(decl.type_path.as_deref(), Some("App"));
}

#[test]
fn rit_test_attribute_marks_an_initializer() {
    let parsed = parse_swift("struct Suite {\n    @Test init() {}\n}\n").unwrap();
    let decl = parsed.decls_at(1, Some(4), "init")[0];
    assert!(decl.test);
    assert!(!decl.main);
}

#[test]
fn rit_nested_type_path_includes_enclosing_enum() {
    let parsed = parse_swift("enum K { struct Builder {} }\n").unwrap();
    let decl = parsed.decls_at(0, Some(9), "Builder")[0];
    assert_eq!(decl.type_path.as_deref(), Some("K.Builder"));
    assert!(!decl.extension);
}

#[test]
fn rit_qualified_extension_and_nested_type_keep_full_paths() {
    let parsed = parse_swift("extension API.Outer { struct Inner {} }\n").unwrap();
    let extension = parsed.decls_at(0, Some(0), "Outer")[0];
    assert_eq!(extension.type_path.as_deref(), Some("API.Outer"));
    assert!(extension.extension);
    let inner = parsed.decls_at(0, Some(22), "Inner")[0];
    assert_eq!(inner.type_path.as_deref(), Some("API.Outer.Inner"));
    assert!(!inner.extension);
}

#[test]
fn rit_type_inside_function_body_has_no_type_path() {
    let parsed = parse_swift("func outer() {\n    struct Local {}\n}\n").unwrap();
    let decl = parsed.decls_at(1, Some(4), "Local")[0];
    assert_eq!(decl.type_path, None);
}

#[test]
fn rit_conditional_compilation_branches_are_transparent_to_type_paths() {
    let parsed = parse_swift("#if DEBUG\nstruct Gizmo {}\n#else\nstruct Gizmo {}\n#endif\n").unwrap();
    let first = parsed.decls_at(1, Some(0), "Gizmo")[0];
    let second = parsed.decls_at(3, Some(0), "Gizmo")[0];
    assert_eq!(first.type_path.as_deref(), Some("Gizmo"));
    assert_eq!(second.type_path.as_deref(), Some("Gizmo"));
}

#[test]
fn rit_protocol_requirements_include_functions_initializers_properties_and_subscripts() {
    let parsed = parse_swift(
        "protocol Serving {\n    func serve()\n    func stop()\n    init()\n    var title: String { get }\n    subscript(index: Int) -> String { get }\n}\n",
    ).unwrap();
    let decl = parsed.decls_at(0, Some(0), "Serving")[0];
    let expected = BTreeSet::from([
        "init".to_string(), "serve".to_string(), "stop".to_string(),
        "subscript".to_string(), "title".to_string(),
    ]);
    assert_eq!(decl.requirements.as_ref(), Some(&expected));
}

#[test]
fn rit_protocol_composition_continuation_preserves_following_declaration_positions() {
    let parsed = parse_swift(
        "@main struct App {\n    let handler: Serving\n        & Stopping\n    @Test func smoke() {}\n}\n",
    ).unwrap();
    assert!(parsed.decls_at(0, Some(0), "App")[0].main);
    assert!(parsed.decls_at(3, Some(4), "smoke")[0].test);
}
