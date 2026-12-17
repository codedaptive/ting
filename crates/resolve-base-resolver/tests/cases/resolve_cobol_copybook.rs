//! `resolve_cobol_copybook`: the member's file by stem, ranked by extension, then directory, then path order
//! (import-resolver.ts:521-560, :3246-3262).

use resolve_base_resolver::JsImportResolver;
use resolve_context_memory::MemoryContext;
use resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::shared_model::{EdgeKind, Language, NodeKind, ReferenceKind};

/// A context of the given indexed files; each gets a file node whose id is its path, except a `!`-prefixed one.
fn project(files: &[&str]) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for file in files {
        let path = file.trim_start_matches('!');
        ctx.add_file(path, "");
        if !file.starts_with('!') {
            let name = path.rsplit('/').next().unwrap();
            ctx.add_node(node(path, NodeKind::File, name, name, path, Language::Cobol, 1));
        }
    }
    ctx
}

#[test]
fn zut_a_copybook_member_resolves_to_the_best_ranked_file() {
    // (case, indexed files, member, importing file, expected target id and confidence)
    let rows: [(&str, &[&str], &str, &str, Option<(&str, f64)>); 9] = [
        ("a .cpy in another directory", &["copy/ABC.cpy"], "ABC", "cbl/MAIN.cbl", Some(("copy/ABC.cpy", 0.9))),
        ("an uppercase extension", &["copy/PAUTBPCB.CPY"], "PAUTBPCB", "cbl/MAIN.cbl", Some(("copy/PAUTBPCB.CPY", 0.9))),
        ("a .cpy beats a same-directory .cbl", &["src/X.cbl", "lib/X.cpy"], "X", "src/MAIN.cbl", Some(("lib/X.cpy", 0.9))),
        ("the importing directory breaks a tie", &["a/Y.cpy", "b/Y.cpy"], "Y", "b/MAIN.cbl", Some(("b/Y.cpy", 0.9))),
        ("path order breaks a full tie", &["b/Z.cpy", "a/Z.cpy"], "Z", "c/MAIN.cbl", Some(("a/Z.cpy", 0.9))),
        ("the member ignores case", &["copy/PAUTBPCB.cpy"], "pautbpcb", "MAIN.cbl", Some(("copy/PAUTBPCB.cpy", 0.9))),
        ("a member no file holds", &["copy/ABC.cpy"], "DFHAID", "cbl/MAIN.cbl", None),
        ("any extension matches when alone", &["lib/x.py"], "x", "cbl/MAIN.cbl", Some(("lib/x.py", 0.9))),
        ("a file without a file node is skipped", &["!a/W.cpy", "b/W.cbl"], "W", "c/MAIN.cbl", Some(("b/W.cbl", 0.9))),
    ];
    for (case, files, member, from, expected) in rows {
        let ctx = project(files);
        let r = uref("main", member, ReferenceKind::Edge(EdgeKind::Imports), from, Language::Cobol, 1);
        let found = JsImportResolver::new().resolve_via_import(&r, &ctx).map(|f| (f.target_node_id, f.confidence));
        let expected = expected.map(|(id, confidence)| (id.to_string(), confidence));
        assert_eq!(found, expected, "{case}");
    }
}
