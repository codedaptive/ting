// codechi:test rit
use super::owner_type_call_edges;
use ::resolve_base::test_support::{context_of, node, uref};
use ::resolve_base::types::{ResolvedBy, ResolvedRef};
use ::shared::EdgeKind::{Calls, References};
use ::shared::Language::{Python, Rust};
use ::shared::NodeKind::{Class, Function, Method, Module, Struct};

#[test]
fn owner_type_call_edges_link_each_distinct_call_site_to_its_type() {
    let mut ctx = context_of(vec![
        node("other", Struct, "Limits", "Limits", "other.rs", Rust, 1),
        node("limits", Struct, "Limits", "Limits", "lib.rs", Rust, 1),
        node("new", Method, "new", "Limits::new", "lib.rs", Rust, 2),
        node("helper", Class, "Helper", "Helper", "a.py", Python, 1),
        node("help", Method, "help", "Helper::help", "a.py", Python, 2),
        node("util", Module, "util", "util", "lib.rs", Rust, 3),
        node("f", Function, "f", "util::f", "lib.rs", Rust, 4),
        node("os", Module, "os", "os", "a.py", Python, 3),
        node("path", Function, "path", "os::path", "a.py", Python, 4),
    ]);
    ctx.add_file("main.rs", "\n\n\n\n          crate::limits::Limits::new()");
    let resolved = |name, language, kind: ::shared::EdgeKind, target, line| {
        let file = if language == Rust { "main.rs" } else { "main.py" };
        let original = uref("caller", name, kind.into(), file, language, line);
        ResolvedRef::new(&original, target, 0.85, ResolvedBy::QualifiedName)
    };
    for (name, language, kind, target, expected) in [
        ("Limits::new", Rust, Calls, "new", Some("limits")),
        ("Helper.help", Python, Calls, "help", Some("helper")),
        ("crate::limits::Limits::new", Rust, Calls, "new", Some("limits")),
        ("m::Limits::new", Rust, Calls, "new", Some("limits")),
        ("pkg.Helper.help", Python, Calls, "help", Some("helper")),
        ("crate::Self::new", Rust, Calls, "new", None),
        ("super::Self::new", Rust, Calls, "new", None),
        ("self.help", Python, Calls, "help", None),
        ("cls.help", Python, Calls, "help", None),
        ("util::f", Rust, Calls, "f", None),
        ("os.path", Python, Calls, "path", None),
        ("Self::new", Rust, Calls, "new", None),
        ("Limits::new", Rust, References, "new", None),
        ("Limits::new::f", Rust, Calls, "new", None),
        ("Helper.help.more", Python, Calls, "help", None),
    ] {
        let edges = owner_type_call_edges(&[resolved(name, language, kind, target, 5)], &ctx);
        assert_eq!(edges.len(), usize::from(expected.is_some()), "{name} {kind:?}");
        if let Some(id) = expected {
            assert_eq!(edges[0].target, id);
            assert_eq!(edges[0].source, "caller");
            assert_eq!(edges[0].kind, References);
            if name == "crate::limits::Limits::new" {
                assert_eq!(edges[0].column, Some(25));
                let metadata = edges[0].metadata.as_ref().unwrap();
                assert_eq!(metadata["resolvedBy"], "qualified-name");
                assert_eq!(metadata["confidence"], 0.85);
            }
        }
    }
    let first = resolved("Limits::new", Rust, Calls, "new", 8);
    let second = resolved("Limits::new", Rust, Calls, "new", 6);
    let edges = owner_type_call_edges(&[first.clone(), second, first], &ctx);
    assert_eq!(edges.iter().map(|e| e.line).collect::<Vec<_>>(), [Some(8), Some(6)]);
}
