// codechi:test zit
use super::{vb_receiver_at, VbReceiver};
use crate::vbnet::vb_test_support::{fixture, reference, theme};
use ::resolve_base::context::MemoryContext;
use ::resolve_base::types::UnresolvedRef;

/// A receiver as (owner ids, typed name, through a type, Color Color); `None` for none.
pub(super) fn shown(at: Option<VbReceiver>) -> Option<(Vec<String>, Option<String>, bool, bool)> {
    at.map(|at| (at.owners.into_iter().map(|o| o.id).collect(), at.typed.map(|t| t.name), at.through_type, at.color_color))
}

fn row(owners: &[&str], typed: Option<&str>, through_type: bool, color_color: bool) -> Option<(Vec<String>, Option<String>, bool, bool)> {
    Some((owners.iter().map(|o| o.to_string()).collect(), typed.map(str::to_string), through_type, color_color))
}

// Fork vbnet-receivers.ts:1493-1525: `{T}` a value, `Me` the type around, `MyBase` its base, an unbound name the type
// it names, a value named like its type the type with "Color Color", a value of another type that type's value.
#[test]
fn zut_vb_receiver_at() {
    let win32 = fixture();
    let theme = theme();
    let caller = reference("move", "x.y", "Caller.vb", 3);
    let shadow = reference("shadow", "x.y", "Caller.vb", 6);
    let form = reference("run", "x.y", "T.vb", 8);
    let rows: Vec<(&str, &MemoryContext, &UnresolvedRef, _)> = vec![
        ("{Win32}", &win32, &caller, row(&["win32"], Some("Win32"), false, false)),
        ("Me", &win32, &caller, row(&["caller"], Some("Caller"), false, false)),
        ("MyBase", &win32, &caller, None),
        ("Win32", &win32, &caller, row(&["win32"], None, true, false)),
        ("[Win32]", &win32, &caller, row(&["win32"], None, true, false)),
        ("Win32", &win32, &shadow, None),
        ("Nope", &win32, &caller, None),
        ("Theme", &theme, &form, row(&["theme"], None, true, true)),
    ];
    for (head, ctx, r, expected) in rows {
        assert_eq!(shown(vb_receiver_at(head, r, ctx)), expected, "{head} from {}", r.from_node_id);
    }
}
