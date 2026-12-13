use super::python_declared_receiver_call;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, NodeKind};

#[test]
fn zut_python_declared_receiver_call() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("ccting.json", r#"{"resolve":[
        {"language":"python","call":"host.<name>","to":["bin/**/<name>.py","share/<name>.py"]},
        {"language":"python","call":"api.<name>","to":["fixed.py"]},
        {"language":"python","call":"api.<name>","to":["share/<name>.py"]},
        {"language":"python","call":"api.<name>","to":["bin/**/<name>.py"]}
    ]}"#);
    for (id, name, path) in [
        ("core", "die", "bin/core/die.py"),
        ("shared", "die", "share/die.py"),
        ("queue", "batch_queue", "bin/batch_queue.py"),
        ("stray", "stray", "other/stray.py"),
    ] {
        ctx.add_node(node(id, NodeKind::Function, name, name, path, Language::Python, 1));
    }
    let mut outer = node("outer", NodeKind::Function, "outer", "outer", "share/die.py", Language::Python, 3);
    outer.end_line = 5;
    ctx.add_node(outer);
    ctx.add_node(node("nested", NodeKind::Function, "die", "outer.die", "share/die.py", Language::Python, 4));
    for (receiver, method, expected) in [
        ("host", "batch_queue", Some(Some("queue"))),
        ("host", "die", Some(None)),
        ("host", "stray", Some(None)),
        ("tools", "batch_queue", None),
        ("api", "die", Some(Some("shared"))),
        ("api", "batch_queue", Some(None)),
    ] {
        let call = format!("{receiver}.{method}");
        let r = uref("run", &call, EdgeKind::Calls.into(), "caller.py", Language::Python, 3);
        let answer = python_declared_receiver_call(receiver, method, &r, &ctx);
        let actual = answer.as_ref().map(|decision| {
            decision.as_ref().map(|found| {
                assert_eq!(found.confidence, 0.9, "{call}");
                assert_eq!(found.resolved_by, ResolvedBy::Declared, "{call}");
                assert!(!found.by_name, "{call}");
                assert!(found.also_targets.is_empty(), "{call}");
                found.target_node_id.as_str()
            })
        });
        assert_eq!(actual, expected, "{call}");
    }
}
