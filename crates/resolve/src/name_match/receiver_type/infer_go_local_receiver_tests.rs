// codechi:test rit
//! A Go receiver's type and what its declaration says (fork name-matcher.ts:23522-23575, then the pattern scan).

use super::go_receiver_fixture::{go_receiver_project, go_ref, RUN_LINE};
use super::infer_go_local_receiver::infer_go_local_receiver;
use crate::driver::go::types::GoTypeRef;
use crate::driver::go::GoMemo;
use ::shared::EdgeKind;

/// (type, raw, file, valued text, asserted, declared, line); `Some(None)` is the fork's null.
type Reading<'a> = (
    Option<&'a str>,
    Option<&'a str>,
    Option<&'a str>,
    Option<Option<&'a str>>,
    Option<Option<GoTypeRef>>,
    Option<Option<&'a str>>,
    Option<usize>,
);

#[test]
fn zut_infer_go_local_receiver() {
    let (ctx, go) = (go_receiver_project(), GoMemo::default());
    let r = go_ref("x.Save", EdgeKind::Calls.into(), RUN_LINE);
    let saver = GoTypeRef { name: "Saver".into(), dir: "store".into() };
    let rows: [(&str, &str, Reading); 11] = [
        ("asserted to an outside type", "f", (Some("Flusher"), Some("http.Flusher"), None, None, Some(None), None, None)),
        ("asserted to a project type", "l", (Some("Saver"), Some("store.Saver"), None, None, Some(Some(saver)), None, None)),
        ("declared through a package", "c", (Some("Store"), Some("store.Store"), None, None, None, Some(Some("store.Store")), None)),
        ("a parameter's pointer type", "s", (Some("Store"), Some("store.Store"), None, None, None, Some(Some("store.Store")), None)),
        ("a composite literal", "b", (Some("Store"), Some("store.Store"), None, None, None, Some(Some("store.Store")), None)),
        ("declared as a type literal", "lit", (None, None, None, None, None, Some(None), None)),
        ("an outside package's call", "ctx", (None, None, None, Some(None), None, None, None)),
        ("an imported function's result", "a", (Some("Store"), Some("Store"), Some("store/store.go"), Some(Some("*Store")), None, None, None)),
        ("a same-package function's result", "g", (Some("Store"), Some("store.Store"), Some("main.go"), Some(Some("*store.Store")), None, None, None)),
        ("only a pattern reads it", "lg", (Some("Store"), Some("store.Store"), None, None, None, None, Some(11))),
        ("nothing declares it", "nobody", (None, None, None, None, None, None, None)),
    ];
    for (label, receiver, want) in rows {
        let (found, d) = infer_go_local_receiver(receiver, &r, &ctx, &go);
        let valued = d.valued.as_ref().map(|v| v.as_ref().map(|t| t.text.as_str()));
        let declared = d.declared.as_ref().map(|t| t.as_deref());
        let got = (found.as_deref(), d.raw.as_deref(), d.file.as_deref(), valued, d.asserted.clone(), declared, d.line);
        assert_eq!(got, want, "{label}");
    }
}
