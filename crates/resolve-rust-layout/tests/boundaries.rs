use resolve_rust_layout::*;

#[test]
fn project_relative_names() {
    for dir in ["", "src/net"] {
        let path = rust_join(dir, "item.rs");
        assert_eq!(rust_parent_dir(&path), dir);
        assert!(!path.starts_with('/'));
        assert!(path.ends_with("item.rs"));
    }
}

#[test]
fn module_ownership() {
    for root in ["lib", "main"] {
        let path = format!("{root}.rs");
        assert_eq!(rust_module_dir(&path), ".");
        assert_eq!(rust_module_name(&path), root);
        assert!(rust_module_path(&path).is_empty());
    }
    for file in ["src/net.rs", "src/net/mod.rs"] {
        assert_eq!(rust_module_dir(file), "src/net");
        assert_eq!(rust_module_name(file), "net");
        assert_eq!(rust_module_path(file), ["net"]);
    }
    for root in ["src", "tests", "examples", "benches"] {
        assert_eq!(rust_module_path(&format!("src/pkg/{root}/a/b.rs")), ["a", "b"]);
    }
    assert_eq!(rust_module_path("other/a.rs"), ["other", "a"]);
}

#[test]
fn contiguous_attributes() {
    let code = "#![a] #[b[c]] #[d]";
    let spans = rust_attributes_before(code, usize::MAX);
    assert_eq!(spans.iter().map(|&(a, b)| &code[a..b]).collect::<Vec<_>>(), ["#[d]", "#[b[c]]"]);
    for text in ["#[a] ]", "#[a] fn", ""] {
        assert!(rust_attributes_before(text, text.len()).is_empty());
    }
}

#[test]
fn final_segment_preserves_empty_names() {
    for (path, name) in [("", ""), ("lib.rs", "lib.rs"), ("src/a.rs", "a.rs"), ("src/", "")] {
        assert_eq!(base_name(path), name);
    }
    assert_eq!(OWNER_LEVELS, 4);
}
