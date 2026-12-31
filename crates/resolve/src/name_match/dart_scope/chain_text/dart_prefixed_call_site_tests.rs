// codechi:test rit
//! Fork `name-matcher.ts:5288-5308`: `dartPrefixedCallSite`.

use super::dart_prefixed_call_site;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

#[test]
fn dart_prefixed_call_site_finds_prefix_dot_name() {
    let rows: [(&str, &str, &str, u32, Option<usize>); 6] = [
        ("p.run(", "void main() { p.run(); }\n", "p", 1, Some(14)),
        ("cascade", "void main() { p..run(); }\n", "p", 1, None),
        ("null-aware", "void main() { p?.run(); }\n", "p", 1, None),
        ("prefix after a dot", "void main() { x.p.run(); }\n", "p", 1, None),
        ("whitespace and a line break", "void main() {\n  p\n    .\n  run();\n}\n", "p", 4, Some(16)),
        ("a different word", "void main() { q.run(); }\n", "p", 1, None),
    ];
    for (label, text, prefix, line, expected) in rows {
        let mut ctx = MemoryContext::default();
        ctx.add_file("lib/main.dart", text);
        let r = uref("main", &format!("{prefix}.run"), EdgeKind::Calls.into(), "lib/main.dart", Language::Dart, line);
        let found = dart_prefixed_call_site(&r, prefix, "run", &ctx, &ExactNameMemo::default());
        assert_eq!(found, expected, "{label}");
    }
}
