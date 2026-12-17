use ::resolve_context_memory::MemoryContext;
use ::resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::shared_model::{EdgeKind, Language, NodeKind};
use resolve_python_fixtures::python_fixture_return_type;

fn fixture(body: &str, signature: &str) -> (MemoryContext, ::resolve_base_model::types::UnresolvedRef) {
    let mut ctx = MemoryContext::default();
    ctx.add_file("conftest.py", &format!("def runner():\n    {body}\n"));
    let mut f = node("fixture", NodeKind::Function, "runner", "runner", "conftest.py", Language::Python, 1);
    f.end_line = if body.contains('\n') { 3 } else { 2 };
    ctx.add_node(f);
    ctx.add_file("tests/test_x.py", &format!("def test_x({signature}):\n    runner.invoke()\n"));
    let mut caller = node("caller", NodeKind::Function, "test_x", "test_x", "tests/test_x.py", Language::Python, 1);
    caller.end_line = 2;
    ctx.add_node(caller);
    let r = uref("caller", "runner.invoke", EdgeKind::Calls.into(), "tests/test_x.py", Language::Python, 2);
    (ctx, r)
}

fn add_fixture(ctx: &mut MemoryContext, id: &str, file: &str, start: u32) {
    let mut f = node(id, NodeKind::Function, "runner", "runner", file, Language::Python, start);
    f.end_line = start + 1;
    ctx.add_node(f);
}

fn add_caller(ctx: &mut MemoryContext, start: u32) -> ::resolve_base_model::types::UnresolvedRef {
    let mut caller = node("caller", NodeKind::Function, "test_x", "test_x", "tests/test_x.py", Language::Python, start);
    caller.end_line = start + 1;
    ctx.add_node(caller);
    uref("caller", "runner.invoke", EdgeKind::Calls.into(), "tests/test_x.py", Language::Python, start + 1)
}

#[test]
fn fixture_return_type_direct_local_and_yield() {
    for body in ["return CliRunner()", "c = CliRunner()\n    return c", "yield CliRunner()"] {
        let (ctx, r) = fixture(body, "runner");
        assert_eq!(python_fixture_return_type("runner", &r, &ctx), Some("CliRunner".into()), "{body}");
    }
}

#[test]
fn fixture_return_type_requires_parameter() {
    let (ctx, r) = fixture("return CliRunner()", "other");
    assert_eq!(python_fixture_return_type("runner", &r, &ctx), None);
}

#[test]
fn fixture_return_type_prefers_nearest_conftest() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("conftest.py", "def runner():\n    return Root()\n");
    ctx.add_file("tests/conftest.py", "def runner():\n    return Near()\n");
    ctx.add_file("tests/test_x.py", "def test_x(runner):\n    runner.invoke()\n");
    add_fixture(&mut ctx, "root", "conftest.py", 1);
    add_fixture(&mut ctx, "near", "tests/conftest.py", 1);
    let r = add_caller(&mut ctx, 1);
    assert_eq!(python_fixture_return_type("runner", &r, &ctx), Some("Near".into()));
}

#[test]
fn fixture_return_type_prefers_own_module() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("tests/conftest.py", "def runner():\n    return Near()\n");
    ctx.add_file(
        "tests/test_x.py",
        "@pytest.fixture\ndef runner():\n    return Local()\ndef test_x(runner):\n    runner.invoke()\n",
    );
    add_fixture(&mut ctx, "near", "tests/conftest.py", 1);
    add_fixture(&mut ctx, "local", "tests/test_x.py", 2);
    let r = add_caller(&mut ctx, 4);
    assert_eq!(python_fixture_return_type("runner", &r, &ctx), Some("Local".into()));
}
