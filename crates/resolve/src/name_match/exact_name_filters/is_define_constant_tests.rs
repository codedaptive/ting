// codechi:test rit
use super::is_define_constant::is_define_constant;
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

fn with_signature(kind: NodeKind, signature: Option<&str>) -> Node {
    let mut n = node("n", kind, "FOO", "FOO", "defs.h", Language::C, 1);
    n.signature = signature.map(Into::into);
    n
}

/// Fork types.ts:596: `#define` at the start, whitespace allowed before and after the `#`.
#[test]
fn define_signatures_match() {
    for signature in ["#define FOO(x) x", "  # define FOO", "\t#\tdefine FOO(a, b)", "#define"] {
        assert!(is_define_constant(&with_signature(NodeKind::Constant, Some(signature))), "{signature}");
    }
}

/// Fork types.ts:596: the `\b` after `define`, and the anchor at the start.
#[test]
fn other_signatures_do_not_match() {
    for signature in ["const int FOO = 1", "#defined FOO", "#define_x FOO", "x #define FOO", "#include <foo.h>", ""] {
        assert!(!is_define_constant(&with_signature(NodeKind::Constant, Some(signature))), "{signature}");
    }
}

/// Fork name-matcher.ts:14545 and index.ts:4382: only a `constant` with a signature is a define.
#[test]
fn only_constants_with_a_signature() {
    assert!(!is_define_constant(&with_signature(NodeKind::Function, Some("#define FOO(x) x"))));
    assert!(!is_define_constant(&with_signature(NodeKind::Constant, None)));
}
