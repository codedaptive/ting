use tool_orphans_parse::{parse_rust, parse_swift};

#[test]
fn rust_marks_only_items_and_inline_test_modules() {
    let source = "// #[test]\nfn ordinary() {}\n#[tokio::test]\nfn check() {}\n#[cfg(test)]\nmod cases { fn f() {} }\n#[cfg(test)] mod external;";
    let parsed = parse_rust(source).unwrap();
    assert_eq!(parsed.cfg_test.len(), 1);
    assert!(!parsed.decls.contains_key(&(1, "ordinary".into())));
    assert!(parsed.decls[&(3, "check".into())][0].test);
}

#[test]
fn swift_extensions_keep_their_type_path_but_local_types_do_not() {
    let parsed = parse_swift("struct A { struct B {} }\nextension A.B {}\nfunc f() { struct Local {} }").unwrap();
    let decls: Vec<_> = parsed.decls.values().flatten().collect();
    assert!(decls.iter().any(|d| d.extension && d.type_path.as_deref() == Some("A.B")));
    assert!(decls.iter().any(|d| d.name == "Local" && d.type_path.is_none()));
}

#[test]
fn declarations_on_one_line_can_be_selected_by_start_column() {
    let source = "#[test] fn f() {} #[rstest] /* gap */ fn f() {}";
    let parsed = parse_rust(source).unwrap();
    let all = parsed.decls_at(0, None, "f");
    let last = source.rfind("fn").unwrap() as u32;
    assert_eq!(all.iter().map(|d| d.col).collect::<Vec<_>>(), [8, last]);
    assert_eq!(parsed.decls_at(0, Some(last), "f"), [all[1]]);
    assert!(parsed.decls_at(1, None, "f").is_empty());
    assert!(parsed.decls_at(0, None, "other").is_empty());
}
