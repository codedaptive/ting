// codechi:test rit
//! Receiver-call decisions through the Python resolver's collaborating files.
//!
//! Fixture vs outside-module order cannot be distinguished by a valid fixture parameter: the parameter binds locally
//! (fork name-matcher.ts:695-710,4743-4756,4951-4953). Outside-module vs global order cannot be distinguished for a
//! module global: its non-import module binding excludes the outside-module case (:1092-1109,1387-1392,4961-4967).

use super::python_receiver_call;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::{ResolvedBy, UnresolvedRef};
use ::shared::{EdgeKind, Language, NodeKind};

fn add_class(ctx: &mut MemoryContext, name: &str, member: &str) {
    let file = format!("{name}.py");
    ctx.add_file(&file, &format!("class {name}:\n    def {member}(self): pass\n"));
    let mut class = node(name, NodeKind::Class, name, name, &file, Language::Python, 1);
    class.end_line = 2;
    ctx.add_node(class);
    let qualified = format!("{name}::{member}");
    let mut method = node(&qualified, NodeKind::Method, member, &qualified, &file, Language::Python, 2);
    method.end_line = 2;
    ctx.add_node(method);
}

fn fixture_case(returned: &str, source: &str, call_line: u32) -> (MemoryContext, UnresolvedRef) {
    let mut ctx = MemoryContext::default();
    ctx.add_file("tests/conftest.py", &format!("@pytest.fixture\ndef runner():\n    return {returned}()\n"));
    let mut fixture = node("fixture", NodeKind::Function, "runner", "runner", "tests/conftest.py", Language::Python, 2);
    fixture.end_line = 3;
    ctx.add_node(fixture);
    ctx.add_file("tests/test_cli.py", source);
    let mut caller = node("caller", NodeKind::Function, "test_x", "test_x", "tests/test_cli.py", Language::Python, 1);
    caller.end_line = call_line;
    ctx.add_node(caller);
    let r = uref("caller", "runner.invoke", EdgeKind::Calls.into(), "tests/test_cli.py", Language::Python, call_line);
    (ctx, r)
}

fn answer(receiver: &str, method: &str, r: &UnresolvedRef, ctx: &MemoryContext) -> Option<Option<(String, ResolvedBy, f64)>> {
    python_receiver_call(receiver, method, r, ctx, &SwiftMemo::default(), &JsImportResolver::new())
        .map(|found| found.map(|m| (m.target_node_id, m.resolved_by, m.confidence)))
}

mod integration {
    use super::*;

    fn reexported_backend(member: &str) -> (MemoryContext, UnresolvedRef) {
        let mut ctx = MemoryContext::default();
        ctx.add_file("pkg/filesystem_backend.py", "class FilesystemBackend:\n    def write(self, job): pass\n    def complete(self, job): pass\n");
        ctx.add_file("pkg/__init__.py", "from .filesystem_backend import FilesystemBackend\n");
        ctx.add_file("tests/test_fb.py", &format!("from pkg import (\n    FilesystemBackend,\n)\ndef test_x(tmp):\n    backend = FilesystemBackend(tmp)\n    backend.{member}(job)\n"));
        let mut class = node("FilesystemBackend", NodeKind::Class, "FilesystemBackend", "FilesystemBackend", "pkg/filesystem_backend.py", Language::Python, 1);
        class.end_line = 3;
        ctx.add_node(class);
        for (name, line) in [("write", 2), ("complete", 3)] {
            let qualified = format!("FilesystemBackend::{name}");
            let mut method = node(&qualified, NodeKind::Method, name, &qualified, "pkg/filesystem_backend.py", Language::Python, line);
            method.end_line = line;
            ctx.add_node(method);
        }
        let mut caller = node("caller", NodeKind::Function, "test_x", "test_x", "tests/test_fb.py", Language::Python, 4);
        caller.end_line = 6;
        ctx.add_node(caller);
        let r = uref("caller", &format!("backend.{member}"), EdgeKind::Calls.into(), "tests/test_fb.py", Language::Python, 6);
        (ctx, r)
    }

    // Fork index.ts:1774-1777,3780-3817 and name-matcher.ts:28365: the dropped call's way back misses the re-export.
    #[test]
    fn zit_python_receiver_call_built_in_method_on_reexported_class_has_no_edge() {
        let (ctx, r) = reexported_backend("write");
        assert_eq!(answer("backend", "write", &r, &ctx), None);
    }

    // Fork bug: the re-exported class really owns the called method.
    #[test]
    #[ignore = "fork bug: the fork's way back (name-matcher.ts:28365) does not follow a package __init__ re-export; correct is FilesystemBackend::write"]
    fn zit_correct_built_in_method_on_reexported_class_reaches_the_method() {
        let (ctx, r) = reexported_backend("write");
        assert_eq!(answer("backend", "write", &r, &ctx), Some(Some(("FilesystemBackend::write".into(), ResolvedBy::InstanceMethod, 0.9))));
    }

    // Fork index.ts:3796-3817: a method outside the built-in set remains eligible for typed dispatch.
    #[test]
    fn zit_python_receiver_call_non_builtin_method_on_reexported_class() {
        let (ctx, r) = reexported_backend("complete");
        assert_eq!(answer("backend", "complete", &r, &ctx), Some(Some(("FilesystemBackend::complete".into(), ResolvedBy::InstanceMethod, 0.9))));
    }

    // Fork index.ts:3808-3816: a project class named as the capitalized receiver keeps the call.
    #[test]
    fn zit_python_receiver_call_builtin_method_with_capitalized_class() {
        let (mut ctx, r) = reexported_backend("write");
        add_class(&mut ctx, "Backend", "unrelated");
        assert_eq!(answer("backend", "write", &r, &ctx), Some(Some(("FilesystemBackend::write".into(), ResolvedBy::InstanceMethod, 0.9))));
    }

    // Fork name-matcher.ts:24588-24591,24639: local inference precedes fixture inference.
    #[test]
    fn zit_python_receiver_call_local_type_precedes_fixture() {
        let (mut ctx, r) = fixture_case("CliRunner", "def test_x(runner):\n    runner = Other()\n    runner.invoke()\n", 3);
        add_class(&mut ctx, "CliRunner", "invoke");
        add_class(&mut ctx, "Other", "invoke");
        assert_eq!(answer("runner", "invoke", &r, &ctx), Some(Some(("Other::invoke".into(), ResolvedBy::InstanceMethod, 0.9))));
    }

    // Fork name-matcher.ts:24639,24834: a fixture's project class supplies an instance method.
    #[test]
    fn zit_python_receiver_call_fixture_method() {
        let (mut ctx, r) = fixture_case("CliRunner", "def test_x(runner):\n    runner.invoke()\n", 2);
        add_class(&mut ctx, "CliRunner", "invoke");
        assert_eq!(answer("runner", "invoke", &r, &ctx), Some(Some(("CliRunner::invoke".into(), ResolvedBy::InstanceMethod, 0.9))));
    }

    // Fork name-matcher.ts:24639,24896: an undeclared fixture type decides no target.
    #[test]
    fn zit_python_receiver_call_fixture_undeclared_type() {
        let (ctx, r) = fixture_case("Outside", "def test_x(runner):\n    runner.invoke()\n", 2);
        assert_eq!(answer("runner", "invoke", &r, &ctx), Some(None));
    }

    // Fork name-matcher.ts:24648,4951-4975: an outside module decides no target.
    #[test]
    fn zit_python_receiver_call_outside_module() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("use.py", "import subprocess\ndef run():\n    subprocess.run(x)\n");
        let mut caller = node("caller", NodeKind::Function, "run", "run", "use.py", Language::Python, 2);
        caller.end_line = 3;
        ctx.add_node(caller);
        let r = uref("caller", "subprocess.run", EdgeKind::Calls.into(), "use.py", Language::Python, 3);
        assert_eq!(answer("subprocess", "run", &r, &ctx), Some(None));
    }

    // Fork name-matcher.ts:1387-1413,24653-24656: a module-global target becomes an instance-method edge.
    #[test]
    fn zit_python_receiver_call_global_target() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("svc.py", "class Service:\n    def delete(self): pass\n_svc = Service()\ndef run():\n    _svc.delete()\n");
        let mut class = node("Service", NodeKind::Class, "Service", "Service", "svc.py", Language::Python, 1);
        class.end_line = 2;
        ctx.add_node(class);
        let mut method = node("Service::delete", NodeKind::Method, "delete", "Service::delete", "svc.py", Language::Python, 2);
        method.end_line = 2;
        ctx.add_node(method);
        ctx.add_node(node("global", NodeKind::Variable, "_svc", "_svc", "svc.py", Language::Python, 3));
        let mut caller = node("caller", NodeKind::Function, "run", "run", "svc.py", Language::Python, 4);
        caller.end_line = 5;
        ctx.add_node(caller);
        let r = uref("caller", "_svc.delete", EdgeKind::Calls.into(), "svc.py", Language::Python, 5);
        assert_eq!(answer("_svc", "delete", &r, &ctx), Some(Some(("Service::delete".into(), ResolvedBy::InstanceMethod, 0.9))));
    }

    // Fork name-matcher.ts:1405-1408,24653-24656: a global without the member leaves the call open.
    #[test]
    fn zit_python_receiver_call_global_missing_member_is_open() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("svc.py", "class Service: pass\n_svc = Service()\ndef run():\n    _svc.delete()\n");
        let mut class = node("Service", NodeKind::Class, "Service", "Service", "svc.py", Language::Python, 1);
        class.end_line = 1;
        ctx.add_node(class);
        ctx.add_node(node("global", NodeKind::Variable, "_svc", "_svc", "svc.py", Language::Python, 2));
        let mut caller = node("caller", NodeKind::Function, "run", "run", "svc.py", Language::Python, 3);
        caller.end_line = 4;
        ctx.add_node(caller);
        let r = uref("caller", "_svc.delete", EdgeKind::Calls.into(), "svc.py", Language::Python, 4);
        assert_eq!(answer("_svc", "delete", &r, &ctx), None);
    }

    // Fork name-matcher.ts:24639-24656: an unbound receiver leaves the call open.
    #[test]
    fn zit_python_receiver_call_unbound_receiver_is_open() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("use.py", "def run():\n    missing.call()\n");
        let mut caller = node("caller", NodeKind::Function, "run", "run", "use.py", Language::Python, 1);
        caller.end_line = 2;
        ctx.add_node(caller);
        let r = uref("caller", "missing.call", EdgeKind::Calls.into(), "use.py", Language::Python, 2);
        assert_eq!(answer("missing", "call", &r, &ctx), None);
    }
}
