// codechi:test zit
use crate::support::e2e::Graph;
use ::shared::{EdgeKind, NodeKind};

fn assert_type_qualified_call(
    g: &Graph,
    caller: (&str, &str),
    target: (&str, &str, NodeKind),
    member: (&str, &str),
    expected: (&str, f64),
    position: (u32, u32),
) {
    let from = g.node_in(caller.0, caller.1);
    let ty = g.node_in(target.0, target.1);
    let method = g.node_in(member.0, member.1);
    assert_eq!(ty.kind, target.2);
    let calls: Vec<_> = g.out_of(|n| n.id == from.id, &[EdgeKind::Calls])
        .into_iter().filter(|(_, n)| n.id == method.id).map(|(e, _)| e).collect();
    assert_eq!(calls.len(), 1, "{} calls {}", caller.1, member.1);
    let call = calls[0];
    let cm = call.metadata.as_ref().unwrap();
    assert_eq!(cm.get("resolvedBy").and_then(|v| v.as_str()), Some(expected.0));
    assert_eq!(cm.get("confidence").and_then(|v| v.as_f64()), Some(expected.1));
    let refs: Vec<_> = g.out_of(|n| n.id == from.id, &[EdgeKind::References])
        .into_iter().filter(|(_, n)| n.id == ty.id).map(|(e, _)| e).collect();
    assert_eq!(refs.len(), 1, "{} references {}", caller.1, target.1);
    let reference = refs[0];
    let rm = reference.metadata.as_ref().unwrap();
    assert_eq!(rm.get("resolvedBy"), cm.get("resolvedBy"));
    assert_eq!(rm.get("confidence"), cm.get("confidence"));
    assert_eq!(rm.get("typeQualified").and_then(|v| v.as_bool()), Some(true));
    assert_eq!((reference.line, reference.column), (Some(position.0), Some(position.1)));
    assert_eq!(reference.line, call.line);
}

fn assert_no_type_ref(g: &Graph, caller: (&str, &str), target: (&str, &str)) {
    let from = g.node_in(caller.0, caller.1);
    let ty = g.node_in(target.0, target.1);
    assert!(g.out_of(|n| n.id == from.id, &[EdgeKind::References])
        .iter()
        .filter(|(e, _)| e.metadata.as_ref().and_then(|m| m.get("typeQualified")).is_some())
        .all(|(_, n)| n.id != ty.id), "{} references {}", caller.1, target.1);
}

#[test]
fn zit_swift_type_qualified_call_references_type_and_calls_member() {
    let file = "Sources/App/Use.swift";
    let g = Graph::index(&[(file,
        "struct Helper { static func help() {} }\nstruct A { struct B { static func c() {} } }\nfunc run() { Helper.help() }\nfunc nested() { A.B.c() }\n")]);
    assert_no_type_ref(&g, (file, "nested"), (file, "A"));
    for (caller, ty, member, pos) in [
        ("run", "Helper", "help", (3, 13)),
        ("nested", "B", "c", (4, 18)),
    ] {
        assert_type_qualified_call(&g, (file, caller), (file, ty, NodeKind::Struct),
            (file, member), ("qualified-name", 0.9), pos);
    }
}

#[test]
fn zit_rust_type_qualified_call_references_type_and_calls_member() {
    let user = "src/user.rs";
    let g = Graph::index(&[
        ("Cargo.toml", "[package]\nname = \"repro\"\n"),
        ("src/lib.rs", "pub mod limits; pub mod m; pub mod user;\n"),
        ("src/limits.rs", "pub struct Limits;\nimpl Limits { pub fn new() -> Self { Limits } pub fn self_call() { Self::new(); } }\npub fn single() { Limits::new(); }\n"),
        ("src/m.rs", "pub struct T;\nimpl T { pub fn new() -> Self { T } }\n"),
        (user, "use crate::limits;\nuse crate::m;\npub fn absolute() {\n    let _ = crate::limits::Limits::new();\n}\npub fn module() {\n    let _ = m::T::new();\n}\npub fn unresolved() { limits::Limits::missing(); }\n"),
    ]);
    for (file, caller, target) in [("src/limits.rs", "self_call", "src/limits.rs"), (user, "unresolved", "src/limits.rs")] {
        assert_no_type_ref(&g, (file, caller), (target, "Limits"));
    }
    for (source, caller, file, ty, resolved, position) in [
        (user, "absolute", "src/limits.rs", "Limits", ("import", 0.9), (4, 27)),
        (user, "module", "src/m.rs", "T", ("import", 0.9), (7, 15)),
        ("src/limits.rs", "single", "src/limits.rs", "Limits", ("qualified-name", 0.95), (3, 18)),
    ] {
        assert_type_qualified_call(&g, (source, caller), (file, ty, NodeKind::Struct),
            (file, "new"), resolved, position);
    }
}

#[test]
fn zit_python_type_qualified_call_references_type_and_calls_member() {
    let file = "app.py";
    let g = Graph::index(&[(file,
        "class Helper:\n    @staticmethod\n    def help():\n        pass\n    def on_self(self):\n        self.help()\n    @classmethod\n    def on_cls(cls):\n        cls.help()\n\ndef on_value(obj):\n    obj.help()\n\ndef run():\n    Helper.help()\n\nclass Inner:\n    @staticmethod\n    def work():\n        pass\n\nclass Outer:\n    Inner: Inner = Inner\n\ndef dotted():\n    Outer.Inner.work()\n")]);
    for caller in ["on_self", "on_cls", "on_value"] {
        assert_no_type_ref(&g, (file, caller), (file, "Helper"));
    }
    for (caller, ty, member, resolved, position) in [
        ("run", "Helper", "help", ("qualified-name", 0.85), (15, 4)),
        ("dotted", "Inner", "work", ("instance-method", 0.85), (26, 10)),
    ] {
        assert_type_qualified_call(&g, (file, caller), (file, ty, NodeKind::Class),
            (file, member), resolved, position);
    }
}
