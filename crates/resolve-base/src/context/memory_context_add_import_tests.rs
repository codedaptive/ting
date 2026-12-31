// codechi:test zut
use super::{MemoryContext, ResolutionContext};

#[test]
fn zut_files_importing() {
    let mut ctx = MemoryContext::default();
    for (from, to) in [("b", "a"), ("b", "c"), ("a", "c"), ("a", "c"), ("d", "d")] {
        ctx.add_import(from, to);
    }
    for (file, expected) in [("b", vec![]), ("a", vec!["b"]), ("c", vec!["a", "b"]), ("d", vec![])] {
        assert_eq!(ctx.files_importing(file), expected, "{file}");
    }
}
