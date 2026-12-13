use resolve_language_fake::graph_node;
use resolve_receiver_words::*;
use shared_model::{Language, NodeKind};

#[test]
fn owner_and_link_use_the_last_named_segment() {
    let mut n = graph_node("run", "file", Language::Scala);
    n.qualified_name = "Outer::Kit.BookPage::run".into();
    assert_eq!(owner_name(&n), Some("BookPage"));
    assert!(shares_receiver_word("book1", &n));
    assert!(!shares_receiver_word("unknown", &n));
    for name in ["run", "::run"] {
        n.qualified_name = name.into();
        assert_eq!(owner_name(&n), None);
    }
    assert_eq!(receiver_link("page.Entry.CONSTANT_2"), "Entry");
    for s in ["", "Entry", "X", "ENTRY"] {
        assert_eq!(receiver_link(s), s);
    }
    assert_eq!(receiver_link("entry.X"), "X");
    assert_eq!(split_camel_case("URLParser.x/lineNumber"), ["URL", "Parser", "line", "Number"]);
}

#[test]
fn type_rules_distinguish_language_and_kind() {
    let mut n = graph_node("n", "file", Language::Scala);
    assert!(!is_method_owner_kind(&n));
    n.kind = NodeKind::Module;
    assert!(is_method_owner_kind(&n));
    n.language = Language::Java;
    assert!(!is_method_owner_kind(&n));
    n.kind = NodeKind::Class;
    assert!(is_method_owner_kind(&n));
    assert!(keeps_type_receiver_open(n.kind, n.language));
    assert!(!keeps_type_receiver_open(NodeKind::Function, n.language));
    assert!(keeps_type_receiver_open(NodeKind::Function, Language::Ruby));
    assert!(names_external_type("TBox", Language::Pascal));
    assert!(!names_external_type("Box", Language::Pascal));
    assert!(!names_external_type("Self", Language::Rust));
    assert!(names_external_type("Box", Language::Rust));
    assert!(!names_external_type("Box", Language::Go));
    assert!(!names_external_type("pkg.Box", Language::Java));
}

#[test]
fn separators_and_method_suffixes_are_distinct() {
    assert!(is_word("a_2"));
    for s in ["", "é", "a.b"] { assert!(!is_word(s)); }
    assert_eq!(split_method_ref("a.b.setX:y:"), Some(("a.b", "setX:y:", true)));
    assert_eq!(split_method_ref("Box::run"), Some(("Box", "run", false)));
    for s in ["", "Box().run", "x.", "x.a!", "x::a::b"] { assert_eq!(split_method_ref(s), None); }
    assert_eq!(split_ruby_method_ref("x.a!"), Some(("x", "a!", true)));
    assert_eq!(split_ruby_method_ref("x.a?"), Some(("x", "a?", true)));
    assert_eq!(split_ruby_method_ref("x.!"), None);
    assert_eq!(split_ruby_method_ref("Box::run"), split_method_ref("Box::run"));
}

#[test]
fn module_items_have_independent_visibility() {
    for kind in [NodeKind::Function, NodeKind::Struct, NodeKind::Enum, NodeKind::Union,
                 NodeKind::TypeAlias, NodeKind::Trait, NodeKind::Constant, NodeKind::Variable] {
        assert!(is_rust_module_item_kind(kind));
    }
    for kind in [NodeKind::Method, NodeKind::EnumMember, NodeKind::Module] {
        assert!(!is_rust_module_item_kind(kind));
    }
}
