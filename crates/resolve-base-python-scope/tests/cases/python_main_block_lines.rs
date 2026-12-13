use resolve_base_python_scope::python_main_block_lines;
use resolve_base_model::context::MemoryContext;

// Fork name-matcher.ts:1232-1244: script body lines are excluded, including an inline statement.
#[test]
fn zut_main_guard_lines() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "if __name__ == '__main__':\n    x = C()\ny = C()\nif '__main__' == __name__: z = C()");
    let lines = python_main_block_lines("a.py", &ctx);
    assert_eq!(lines.len(), 2);
    assert!(lines.contains(&1));
    assert!(lines.contains(&3));
}

// Fork name-matcher.ts:1242: the block runs over blank lines and ends at the next line starting in column one; a
// guard with more after `__main__` than `:` is no guard.
