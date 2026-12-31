// codechi:test rit
use super::python_import_keys;
use ::resolve_base::context::MemoryContext;

// Fork name-matcher.ts:1067-1089: import aliases retain their module keys.
#[test]
fn zut_import_keys_find_aliases() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "import a.b as x\nfrom c import x\n");
    let keys = python_import_keys("x", "a.py", &ctx);
    assert_eq!(keys.len(), 2);
    assert!(keys.contains("a.b:*"));
    assert!(keys.contains("c:x"));
}

// Fork name-matcher.ts:1083-1087: a parenthesized import is read across its lines; other names give no key.
#[test]
fn zut_import_keys_multi_line_and_other_names() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "from a import (\n    y,\n    x,\n)\nfrom b import y\nx = 1\n");
    let keys = python_import_keys("x", "a.py", &ctx);
    assert_eq!(keys.len(), 1);
    assert!(keys.contains("a:x"));
}
