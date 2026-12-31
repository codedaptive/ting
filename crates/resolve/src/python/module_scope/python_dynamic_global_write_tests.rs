// codechi:test rit
use super::python_dynamic_global_write;
use ::resolve_base::context::MemoryContext;

// Fork name-matcher.ts:1349-1374: writing the name through globals is unknown, a literal read is safe.
#[test]
fn zut_dynamic_global_write_distinguishes_read_from_write() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("write.py", "globals()['x'] = C()\n");
    ctx.add_file("read.py", "y = globals()['x']\n");
    assert!(python_dynamic_global_write("x", "write.py", &ctx));
    assert!(!python_dynamic_global_write("x", "read.py", &ctx));
}
