// codechi:test rit
use super::python_fixture_return_type;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

mod integration {
    use super::*;

    fn fixture(body: &str, signature: &str) -> (MemoryContext, ::resolve_base::types::UnresolvedRef) {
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

    #[test]
    fn zit_regex_once_distinct_fixture_parameter_names_and_prefix_decoy() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("conftest.py", "def client():\n    return Client()\ndef service():\n    return Service()\n");
        for (name, start) in [("client", 1), ("service", 3)] {
            let mut f = node(name, NodeKind::Function, name, name, "conftest.py", Language::Python, start);
            f.end_line = start + 1;
            ctx.add_node(f);
        }
        ctx.add_file("tests/test_x.py", "def test_both(client_x, client, service):\n    pass\ndef test_decoy(client_x=client):\n    pass\n");
        for (id, start) in [("both", 1), ("decoy", 3)] {
            let mut f = node(id, NodeKind::Function, id, id, "tests/test_x.py", Language::Python, start);
            f.end_line = start + 1;
            ctx.add_node(f);
        }
        let r = uref("both", "call", EdgeKind::Calls.into(), "tests/test_x.py", Language::Python, 2);
        assert_eq!(python_fixture_return_type("client", &r, &ctx), Some("Client".into()));
        assert_eq!(python_fixture_return_type("service", &r, &ctx), Some("Service".into()));
        let r = uref("decoy", "call", EdgeKind::Calls.into(), "tests/test_x.py", Language::Python, 4);
        assert_eq!(python_fixture_return_type("client", &r, &ctx), None);
    }

    #[test]
    fn zit_regex_once_fixture_parameters_and_return_locals_are_independent() {
        let (ctx, r) = fixture("return Runner()", "runnerX=runner");
        assert_eq!(python_fixture_return_type("runner", &r, &ctx), None);
        let (ctx, r) = fixture("itemX = Wrong(); item = Right()\n    return item", "runner");
        assert_eq!(python_fixture_return_type("runner", &r, &ctx), None);
        let (ctx, r) = fixture("item = First()\n    return item", "runner");
        assert_eq!(python_fixture_return_type("runner", &r, &ctx), Some("First".into()));
        let (ctx, r) = fixture("other = Second()\n    return other", "runner");
        assert_eq!(python_fixture_return_type("runner", &r, &ctx), Some("Second".into()));
    }

    // Fork name-matcher.ts:4753-4768: direct return, local return and yield identify a class.
    #[test]
    fn zit_fixture_return_type_direct_local_and_yield() {
        for body in ["return CliRunner()", "c = CliRunner()\n    return c", "yield CliRunner()"] {
            let (ctx, r) = fixture(body, "runner");
            assert_eq!(python_fixture_return_type("runner", &r, &ctx), Some("CliRunner".into()), "{body}");
        }
    }

    // Fork name-matcher.ts:4753-4768: a lowercase callee is not a fixture class.
    #[test]
    fn zit_fixture_return_type_rejects_lowercase() {
        let (ctx, r) = fixture("return make()", "runner");
        assert_eq!(python_fixture_return_type("runner", &r, &ctx), None);
    }

    // Fork name-matcher.ts:4753-4756: the receiver must be the caller's parameter.
    #[test]
    fn zit_fixture_return_type_requires_parameter() {
        let (ctx, r) = fixture("return CliRunner()", "other");
        assert_eq!(python_fixture_return_type("runner", &r, &ctx), None);
    }

    fn add_fixture(ctx: &mut MemoryContext, id: &str, file: &str, start: u32) {
        let mut f = node(id, NodeKind::Function, "runner", "runner", file, Language::Python, start);
        f.end_line = start + 1;
        ctx.add_node(f);
    }

    fn add_caller(ctx: &mut MemoryContext, start: u32) -> ::resolve_base::types::UnresolvedRef {
        let mut caller = node("caller", NodeKind::Function, "test_x", "test_x", "tests/test_x.py", Language::Python, start);
        caller.end_line = start + 1;
        ctx.add_node(caller);
        uref("caller", "runner.invoke", EdgeKind::Calls.into(), "tests/test_x.py", Language::Python, start + 1)
    }

    // Fork name-matcher.ts:4759: of the fixtures in reach, the nearest conftest.py (the longer path) wins.
    #[test]
    fn zit_fixture_return_type_prefers_nearest_conftest() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("conftest.py", "def runner():\n    return Root()\n");
        ctx.add_file("tests/conftest.py", "def runner():\n    return Near()\n");
        ctx.add_file("tests/test_x.py", "def test_x(runner):\n    runner.invoke()\n");
        add_fixture(&mut ctx, "root", "conftest.py", 1);
        add_fixture(&mut ctx, "near", "tests/conftest.py", 1);
        let r = add_caller(&mut ctx, 1);
        assert_eq!(python_fixture_return_type("runner", &r, &ctx), Some("Near".into()));
    }

    // Fork name-matcher.ts:4759: a fixture in the test's own module wins over any conftest.py fixture.
    #[test]
    fn zit_fixture_return_type_prefers_own_module() {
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
}
