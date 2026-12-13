use resolve_dart_chain_text::*;
use resolve_dart_memo::DartCode;
use resolve_language_fake::call;
use shared_model::Language;

#[test]
fn group_limits() {
    assert_eq!(dart_group_close("(())", 0), Some(3));
    assert_eq!(dart_group_close(&format!("({})", "x".repeat(7999)), 0), None);
    assert_eq!(dart_group_open("(f()", 4), Some(0));
    assert_eq!(dart_group_open("(;x", 3), None);
    assert_eq!(dart_group_open(&format!("({}", "x".repeat(3999)), 4000), None);
    assert_eq!(dart_type_arguments_end("<A<B>>()", 0), Some(5));
    for text in ["<A>;", "<A(", "<A;>()"] {
        assert_eq!(dart_type_arguments_end(text, 0), None);
    }
    assert_eq!(dart_type_arguments_end(&format!("<{}>()", "A".repeat(399)), 0), None);
    assert_eq!(dart_simple_type_name("p.Item?<T>").as_deref(), Some("Item"));
    for text in ["", "1A", "a b"] {
        assert_eq!(dart_simple_type_name(text), None);
    }
}

#[test]
fn source_offset() {
    let code = DartCode { text: "x\nrun run".into(), line_starts: vec![0, 2], parts: vec![], part_of: None };
    let mut r = call("run", Language::Dart);
    for line in [0, 1, 3] {
        r.line = line;
        assert_eq!(dart_name_start(&r, &code), None);
    }
    r.line = 2;
    for (column, start) in [(4, 6), (7, 6), (1, 2)] {
        r.column = column;
        assert_eq!(dart_name_start(&r, &code), Some(start));
    }
}

#[test]
fn chain_order() {
    let text = "x?.run<T>()[0]";
    let chain = read_dart_chain(text, text.len() - 1).unwrap();
    assert!(matches!(chain.head, DartChainHead::Name { ref name, .. } if name == "x"));
    assert_eq!(chain.links.len(), 2);
    assert_eq!(chain.links[0].name, "run");
    assert!(chain.links[0].call && chain.links[1].index);
    assert_eq!(chain.links[0].type_args, ["T"]);
    for text in ["x..run", "x)", &format!("x{}", ".a".repeat(32))] {
        assert!(read_dart_chain(text, text.len() - 1).is_none());
    }
}
