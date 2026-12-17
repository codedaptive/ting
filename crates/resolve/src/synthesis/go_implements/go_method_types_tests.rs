// codechi:test zut
//! Fork 4fdda779 callback-synthesizer.ts:986-1022 (`goItemTypes`, `goComparableType`, `goMethodTypes`).

use super::go_method_types;

#[test]
fn zut_go_method_types() {
    let rows: &[(Option<&str>, Option<&[Option<&str>]>)] = &[
        (Some("(ctx context.Context, a, b int) (int, error)"), Some(&[Some("Context"), Some("int"), Some("int"), Some("int"), Some("error")])),
        (Some("(p []uint8, r int32) (n int, err error)"), Some(&[Some("[]byte"), Some("rune"), Some("int"), Some("error")])),
        (Some("(a myuint8, b int32x)"), Some(&[Some("myuint8"), Some("int32x")])),
        (Some("(c *caddy.Context, m map[string]foo.Bar)"), Some(&[Some("*Context"), Some("map[string]Bar")])),
        (Some("(x a.b.C)"), Some(&[Some("C")])),
        (Some("(chan int, map[string]int)"), Some(&[Some("chanint"), Some("map[string]int")])),
        (Some("(v interface{}) any"), Some(&[Some("any"), Some("any")])),
        (Some("(f func(int) error, s struct{ X int }, i interface{ M() })"), Some(&[None, None, None])),
        (Some("()"), Some(&[])),
        (Some("x"), None),
        (None, None),
    ];
    for (signature, want) in rows {
        let want = want.map(|types| types.iter().map(|t| t.map(str::to_string)).collect::<Vec<_>>());
        assert_eq!(go_method_types(*signature), want, "{signature:?}");
    }
}
