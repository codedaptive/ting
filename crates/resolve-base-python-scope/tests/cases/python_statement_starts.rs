use resolve_base_python_scope::python_statement_starts;
use resolve_base_model::context::MemoryContext;

// Fork name-matcher.ts:567-589: brackets and backslashes continue statements, but quoted brackets do not.
#[test]
fn zut_statement_starts_continuations_and_strings() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "a = [\n  1,\n]\nb = 1 + \\\n  2\nc = '('\nd = 3");
    assert_eq!(python_statement_starts("a.py", &ctx), vec![true, false, false, true, false, true, true]);
}

// Fork name-matcher.ts:583: a stray closing bracket does not take the depth below zero.
#[test]
fn zut_statement_starts_stray_close_bracket() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", ")\nx = (\n1)\ny = 2");
    assert_eq!(python_statement_starts("a.py", &ctx), vec![true, true, false, true]);
}
