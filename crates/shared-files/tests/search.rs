use shared_files::useful_file;

#[test]
fn useful_paths() {
    assert!(useful_file("src/lib.rs", false));
    assert!(useful_file("src/__test__", false));
    assert!(!useful_file("src/lib.rs", true));
    for path in ["x.generated.rs", "tests/foo.rs", "examples/lib.rs", "src/__TeSt__/lib.rs"] {
        assert!(!useful_file(path, false), "{path}");
    }
}
