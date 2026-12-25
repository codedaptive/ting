// codechi:test zut
use super::JsImportResolver;
use crate::context::MemoryContext;
use ::shared::Language;

#[test]
fn zut_wildcard_chain() {
    for (case, edges, expected) in [
        ("none", vec![], vec!["a.ts"]),
        ("one hop", vec![("a.ts", "b")], vec!["a.ts", "b.ts"]),
        (
            "two hops breadth first",
            vec![("a.ts", "c"), ("a.ts", "b"), ("c.ts", "d")],
            vec!["a.ts", "c.ts", "b.ts", "d.ts"],
        ),
        ("cycle", vec![("a.ts", "b"), ("b.ts", "a")], vec!["a.ts", "b.ts"]),
        (
            "depth cut",
            vec![
                ("a.ts", "b"), ("b.ts", "c"), ("c.ts", "d"),
                ("d.ts", "e"), ("e.ts", "f"), ("f.ts", "g"),
                ("g.ts", "h"), ("h.ts", "i"), ("i.ts", "j"),
            ],
            vec!["a.ts", "b.ts", "c.ts", "d.ts", "e.ts", "f.ts", "g.ts", "h.ts", "i.ts"],
        ),
    ] {
        let mut ctx = MemoryContext::default();
        for path in ["a.ts", "b.ts", "c.ts", "d.ts", "e.ts", "f.ts", "g.ts", "h.ts", "i.ts", "j.ts"] {
            let mut text = String::new();
            for &(from, to) in &edges {
                if from == path {
                    text.push_str(&format!("export * from './{to}';\n"));
                }
            }
            ctx.add_file(path, &text);
        }
        assert_eq!(
            JsImportResolver::new().wildcard_chain(&ctx, "a.ts", Language::Typescript),
            expected,
            "{case}"
        );
    }
}
