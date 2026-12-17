// codechi:test rit
use super::super::vb_test_support::{reference, vb};
use super::vb_local_binding;
use crate::vbnet::types::{VbBinding, VbType};
use ::resolve_base::context::MemoryContext;
use ::shared::NodeKind;

fn typed(name: &str) -> Option<VbBinding> {
    Some(VbBinding::Type(VbType { name: name.to_string(), ..VbType::default() }))
}

// Fork vbnet-receivers.ts:351-418.
#[test]
fn zut_vb_local_binding_is_the_nearest_binding_in_scope() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "C.vb",
        "Public Class C\n    Public Sub Run(ByVal a As Foo)\n        Dim b As Bar\n        a.Go()\n        Dim a As Baz ' Dim a As Gone\n        a.Go()\n        b.Go()\n    End Sub\n    Public Sub Other()\n        a.Go()\n        Dim c = New Qux()\n        ab.Go()\n    End Sub\nEnd Class\n",
    );
    for n in [
        vb("class", NodeKind::Class, "C", "C", "C.vb", 1, 14),
        vb("run", NodeKind::Method, "Run", "C::Run", "C.vb", 2, 8),
        vb("other", NodeKind::Method, "Other", "C::Other", "C.vb", 9, 13),
    ] {
        ctx.add_node(n);
    }
    // (name, from, line, binding and its 1-based line)
    let rows = [
        ("a", "run", 4, typed("Foo").zip(Some(2))),
        ("a", "run", 6, typed("Baz").zip(Some(5))),
        ("A", "run", 4, typed("Foo").zip(Some(2))),
        ("b", "run", 7, typed("Bar").zip(Some(3))),
        // The binding above the scope's start does not count.
        ("a", "other", 10, None),
        // The reference's own line counts.
        ("c", "other", 11, typed("Qux").zip(Some(11))),
        ("ab", "other", 12, None),
        // A name that is no single word is on no line of the word index, though the line's pattern would bind it.
        ("Dim b", "run", 4, None),
        ("a", "run", 0, None),
        ("a", "other", 40, None),
    ];
    for (name, from, line, want) in rows {
        assert_eq!(vb_local_binding(name, &reference(from, name, "C.vb", line), &ctx), want, "{name} at {line}");
    }
}
