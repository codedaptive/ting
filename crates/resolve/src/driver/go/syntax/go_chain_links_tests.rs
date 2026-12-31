// codechi:test zit
use super::{go_chain_links, GoChainLinkKind};
use GoChainLinkKind::{Assert, Call, Composite, Index, Operand, Select};

#[test]
fn reads_each_link_and_where_reading_stopped() {
    // Fork name-matcher.ts:26648-26707.
    let rows: [(&str, bool, &[(GoChainLinkKind, &str)], usize); 10] = [
        ("a.b(c).d", false, &[(Operand, "a"), (Select, "b"), (Call, "c"), (Select, "d")], 8),
        ("x.(T).M()", false, &[(Operand, "x"), (Assert, "T"), (Select, "M"), (Call, "")], 9),
        (
            "(*in)[i].DeepCopyInto(&(*out)[i])",
            false,
            &[(Operand, "*in"), (Index, "i"), (Select, "DeepCopyInto"), (Call, "&(*out)[i]")],
            33,
        ),
        ("a.\n  b", false, &[(Operand, "a"), (Select, "b")], 6),
        ("a\n.b", false, &[(Operand, "a")], 1),
        ("f(x", false, &[(Operand, "f"), (Call, "")], 1),
        ("s[1:2] rest", false, &[(Operand, "s"), (Index, "1:2")], 7),
        (
            "query.Card{x: 1}.M",
            true,
            &[(Operand, "query"), (Select, "Card"), (Composite, "x: 1"), (Select, "M")],
            18,
        ),
        ("query.Card{x: 1}.M", false, &[(Operand, "query"), (Select, "Card")], 10),
        ("1x", false, &[], 0),
    ];
    for (text, composite, want, want_end) in rows {
        let (links, end) = go_chain_links(text, 0, composite);
        let got: Vec<(GoChainLinkKind, &str)> = links.iter().map(|l| (l.kind, l.text.as_str())).collect();
        assert_eq!((got.as_slice(), end), (want, want_end), "{text:?} composite={composite}");
    }
}
