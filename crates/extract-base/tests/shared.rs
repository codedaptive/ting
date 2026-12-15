use extract_base::c_family::{c_include_import, c_type_alias_kind};
use extract_base::components::{component_name, component_node};
use extract_base::cpp_methods::normalize_cpp_return_type;
use extract_base::text::js_trimmed;
use extract_base_context::ImportHookOutcome;
use extract_base_positions::WalkSource;
use shared_model::{Language, NodeKind};

#[test]
fn include_paths_and_computed_includes_are_distinct() {
    let text = "#include <sys.h>\n#include \"a.h\"\n#include NAME\n";
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&kernel::langs::grammar_for("c").unwrap()).unwrap();
    let tree = parser.parse(text, None).unwrap();
    let source = WalkSource::utf8(text);
    for (i, name) in ["sys.h", "a.h"].into_iter().enumerate() {
        let node = tree.root_node().named_child(i).unwrap();
        let ImportHookOutcome::Handled(info) = c_include_import(node, &source) else { panic!("missing {name}") };
        assert_eq!(info.module_name, name);
        assert_eq!(info.signature, text.lines().nth(i).unwrap());
        assert!(!info.handled_refs);
    }
    assert!(matches!(c_include_import(tree.root_node().named_child(2).unwrap(), &source), ImportHookOutcome::Declined));
}

#[test]
fn typedefs_need_a_body() {
    let text = "typedef enum { A } E; typedef struct { int a; } S; typedef union { int b; } U; typedef struct F F;";
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&kernel::langs::grammar_for("c").unwrap()).unwrap();
    let tree = parser.parse(text, None).unwrap();
    for (i, kind) in [Some(NodeKind::Enum), Some(NodeKind::Struct), Some(NodeKind::Union), None].into_iter().enumerate() {
        assert_eq!(c_type_alias_kind(tree.root_node().named_child(i).unwrap()), kind);
    }
}

#[test]
fn return_types_exclude_builtins_and_non_identifiers() {
    for ty in ["", "void", "int", "auto", "A B", "3bad"] {
        assert_eq!(normalize_cpp_return_type(&ty.encode_utf16().collect::<Vec<_>>()), None, "{ty}");
    }
    for ty in ["const n::Box&", "std::unique_ptr<Box>", "optional<Box>", "Box<T>"] {
        assert_eq!(normalize_cpp_return_type(&ty.encode_utf16().collect::<Vec<_>>()).as_deref(), Some("Box"), "{ty}");
    }
}

#[test]
fn component_suffixes_obey_the_host_case_rule() {
    assert_eq!(component_name("x/y/App.vue", &["vue"], false), "App");
    assert_eq!(component_name("x\\App.CSHTML", &["razor", "cshtml"], true), "App");
    assert_eq!(component_name("A.VUE", &["vue"], false), "A.VUE");
    assert_eq!(component_name("src/", &["vue"], false), "src/");
    assert_eq!(component_name("", &[], true), "");
}

#[test]
fn component_spans_cover_the_last_line_even_when_empty() {
    for (view, end) in [(&b""[..], (1, 0)), (b"a\nbc", (2, 2)), (b"a\n", (2, 0))] {
        let node = component_node("x/App.vue", view, Language::Vue, "App", 17);
        assert_eq!((node.end_line, node.end_column), end);
        assert_eq!(node.qualified_name, "x/App.vue::App");
        assert_eq!((node.is_exported, node.updated_at), (Some(true), 17));
    }
}

#[test]
fn trimming_includes_bom_and_preserves_next_line() {
    assert_eq!(js_trimmed("\u{feff} x\u{2003}"), "x");
    assert_eq!(js_trimmed("\u{85}x\u{85}"), "\u{85}x\u{85}");
    assert_eq!(js_trimmed(" \r\n"), "");
}

#[test]
fn words_allow_digits_at_the_start_but_require_ascii_word_characters() {
    use extract_base::text::is_js_word;
    for word in ["9", "_", "b2_C"] {
        assert!(is_js_word(word));
    }
    for other in ["", "a-b", "é", "a b"] {
        assert!(!is_js_word(other));
    }
}

#[test]
fn first_named_child_matches_only_direct_children_of_that_kind() {
    use extract_base::tree_sitter::named_child_of_kind;
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&kernel::langs::grammar_for("c").unwrap()).unwrap();
    let tree = parser.parse("int a; int b;", None).unwrap();
    let root = tree.root_node();
    assert_eq!(named_child_of_kind(root, "declaration"), root.named_child(0));
    assert_eq!(named_child_of_kind(root, "identifier"), None);
    assert_eq!(named_child_of_kind(root.named_child(0).unwrap(), ";"), None);
}
