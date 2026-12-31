// codechi:test zut
use super::extract_tail_ident::extract_tail_ident;

// Fork go.ts:181-186; express.ts:13-17.
#[test]
fn zut_tail_identifier_from_qualified_expression() {
    assert_eq!(extract_tail_ident("pkg.Sub.handler"), Some("handler".to_string()));
}

// Fork go.ts:181-186; express.ts:13-17.
#[test]
fn zut_whitespace_and_one_empty_call_are_removed() {
    assert_eq!(extract_tail_ident("  pkg . Sub . handler ( ) \n"), Some("handler".to_string()));
    assert_eq!(extract_tail_ident("h()"), Some("h".to_string()));
    assert_eq!(extract_tail_ident(" obj . handler ( ) "), Some("handler".to_string()));
    assert_eq!(extract_tail_ident(" handler ( ) ( ) "), None);
}

// Fork go.ts:181-186; express.ts:13-17.
#[test]
fn zut_tail_must_be_ascii_identifier_at_a_segment_boundary() {
    for expr in ["", "123", "pkg.9handler", "handler(arg)", "pkg.handler()()", "éhandler", "pkg.", "obj.2bad", "obj.$handler", "obj.handler(arg)"] {
        assert_eq!(extract_tail_ident(expr), None, "{expr}");
    }
    assert_eq!(extract_tail_ident("pkg._h9"), Some("_h9".to_string()));
    assert_eq!(extract_tail_ident("service._handle2"), Some("_handle2".to_string()));
    assert_eq!(extract_tail_ident("handler"), Some("handler".to_string()));
}
