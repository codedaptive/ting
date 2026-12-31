// codechi:test zut
use super::{vb_member_path, VbMemberPath};

// Fork vbnet-receivers.ts:1438-1445 (`VB_MEMBER_PATH`) and :1731 (links without the leading dot).
#[test]
fn zut_vb_member_path() {
    let path = |head: &str, links: &[&str], member: &str| {
        Some(VbMemberPath { head: head.into(), links: links.iter().map(|l| l.to_string()).collect(), member: member.into() })
    };
    for (name, expected) in [
        ("AppSession.SessionId", path("AppSession", &[], "SessionId")),
        ("Me._h.Title", path("Me", &["_h"], "Title")),
        ("{BoolParam}.Switch", path("{BoolParam}", &[], "Switch")),
        ("{List(Of T)}.Count", path("{List(Of T)}", &[], "Count")),
        ("a.[b].c.[d]", path("a", &["[b]", "c"], "[d]")),
        ("Win32", None),
        ("x.y()", None),
        ("{a{b}}.c", None),
        ("1a.b", None),
        ("a..b", None),
    ] {
        assert_eq!(vb_member_path(name), expected, "{name}");
    }
}
