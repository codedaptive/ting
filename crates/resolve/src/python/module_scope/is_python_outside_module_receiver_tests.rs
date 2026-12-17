// codechi:test rit
use super::is_python_outside_module_receiver;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

// Fork name-matcher.ts:4951-4975: an external import is outside unless rebound or indexed as a project module.
#[test]
fn zut_outside_module_import_and_project_file() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "import subprocess\ndef f():\n    subprocess.run()\n");
    let mut f = node("f", NodeKind::Function, "f", "f", "a.py", Language::Python, 2);
    f.end_line = 3;
    ctx.add_node(f);
    let r = uref("f", "subprocess.run", EdgeKind::Calls.into(), "a.py", Language::Python, 3);
    assert!(is_python_outside_module_receiver("subprocess", &r, &ctx));
    ctx.add_file("subprocess.py", "");
    assert!(!is_python_outside_module_receiver("subprocess", &r, &ctx));
}

// Fork name-matcher.ts:4953: the calling function rebinding the name makes it a local, not the module.
#[test]
fn zut_outside_module_local_binding_is_not_outside() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "import subprocess\ndef f():\n    subprocess = Wrapper()\n    subprocess.run()\n");
    let mut f = node("f", NodeKind::Function, "f", "f", "a.py", Language::Python, 2);
    f.end_line = 4;
    ctx.add_node(f);
    let r = uref("f", "subprocess.run", EdgeKind::Calls.into(), "a.py", Language::Python, 4);
    assert!(!is_python_outside_module_receiver("subprocess", &r, &ctx));
}
