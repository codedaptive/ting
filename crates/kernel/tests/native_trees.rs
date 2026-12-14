use kernel::{python, rustlang};

#[test]
fn rust_tree_and_tables() {
    let src = "pub fn f() { println!(\"ü\"); }";
    let (rows, tree) = rustlang::extract_with_tree("lib.rs", src).unwrap();
    assert_eq!(tree.root_node().kind(), "source_file");
    assert_eq!(tree.root_node().end_byte(), src.len());
    assert!(!rows.edges.is_empty());
    let flat = rustlang::extract("lib.rs", src).unwrap();
    assert_eq!((rows.nodes, rows.edges, rows.refs, rows.arena), (flat.nodes, flat.edges, flat.refs, flat.arena));
    assert!(rustlang::extract_with_tree("lib.rs", "fn bad(").err().unwrap().starts_with("defer:"));
}

#[test]
fn python_tree_and_tables() {
    let src = "def f(): return 'ü'";
    let (rows, tree) = python::extract_with_tree("f.py", src).unwrap();
    assert_eq!(tree.root_node().kind(), "module");
    assert_eq!(tree.root_node().end_byte(), src.len());
    assert!(!rows.edges.is_empty());
    let flat = python::extract("f.py", src).unwrap();
    assert_eq!((rows.nodes, rows.edges, rows.refs, rows.arena), (flat.nodes, flat.edges, flat.refs, flat.arena));
    assert!(python::extract_with_tree("f.py", "def bad(").err().unwrap().starts_with("defer:"));
}
