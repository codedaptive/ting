// codechi:test zut
//! Fork 4fdda779 callback-synthesizer.ts:976-984 (`goSignatureArity`); the worked examples are its doc comments'.

use super::go_signature_arity;

#[test]
fn zut_go_signature_arity() {
    let rows: &[(Option<&str>, Option<&str>)] = &[
        (Some("(ctx context.Context, a, b int) (int, error)"), Some("3/2")),
        (Some("(ctx context.Context, keys ...string) (int, error)"), Some("2/2")),
        (Some("(w io.Writer) error"), Some("1/1")),
        (Some("()"), Some("0/0")),
        (None, None),
        (Some("x"), None),
    ];
    for (signature, want) in rows {
        assert_eq!(go_signature_arity(*signature).as_deref(), *want, "{signature:?}");
    }
}
