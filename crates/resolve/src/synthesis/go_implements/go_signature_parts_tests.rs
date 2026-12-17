// codechi:test zut
//! Fork 4fdda779 callback-synthesizer.ts:958-974 (`goSignatureParts`).

use super::go_signature_parts::go_signature_parts;

#[test]
fn zut_go_signature_parts() {
    let rows: &[(Option<&str>, Option<(&[&str], &[&str])>)] = &[
        (Some("(ctx context.Context, a, b int) (int, error)"), Some((&["ctx context.Context", "a", "b int"], &["int", "error"]))),
        (Some("(a int) error"), Some((&["a int"], &["error"]))),
        (Some("(a int) *T"), Some((&["a int"], &["*T"]))),
        (Some("  (x int)  "), Some((&["x int"], &[]))),
        (Some("()"), Some((&[], &[]))),
        (Some("() (n int, err error)"), Some((&[], &["n int", "err error"]))),
        (None, None),
        (Some(""), None),
        (Some("func()"), None),
        (Some("(a int"), None),
        (Some("(a int) (b"), None),
        (Some("(a int) (b int) extra"), None),
    ];
    for (signature, want) in rows {
        let owned = |items: &[&str]| items.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let want = want.map(|(params, results)| (owned(params), owned(results)));
        assert_eq!(go_signature_parts(*signature), want, "{signature:?}");
    }
}
