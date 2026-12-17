// codechi:test rit
use super::retarget_swift_overload::retarget_swift_overload;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::Visibility;

const SRC: &str = "class T {
    func tableView(_ t: Int, numberOfRowsInSection s: Int) -> Int { 0 }
    func tableView(_ t: Int, titleForHeaderInSection s: Int) -> Int {
        return self.tableView(t, numberOfRowsInSection: s)
    }
}
";

fn ctx() -> MemoryContext {
    let mut c = MemoryContext::default();
    c.add_file("T.swift", SRC);
    for (id, line) in [("rows", 2), ("title", 3)] {
        let mut n = node(
            id,
            NodeKind::Method,
            "tableView",
            "T::tableView",
            "T.swift",
            Language::Swift,
            line,
        );
        n.end_line = if id == "rows" { 2 } else { 5 };
        c.add_node(n);
    }
    c
}

#[test]
fn a_call_moves_to_the_one_overload_its_labels_fit() {
    let c = ctx();
    let mut r = uref(
        "title",
        "tableView",
        EdgeKind::Calls.into(),
        "T.swift",
        Language::Swift,
        4,
    );
    r.column = 20;
    let found = ResolvedRef::new(&r, "title", 0.9, ResolvedBy::ExactMatch);
    assert_eq!(
        retarget_swift_overload(found, &r, &c).target_node_id,
        "rows"
    );
    // A fitting answer, or another language, stays.
    let fits = ResolvedRef::new(&r, "rows", 0.9, ResolvedBy::ExactMatch);
    assert_eq!(retarget_swift_overload(fits, &r, &c).target_node_id, "rows");
    let mut kotlin = r.clone();
    kotlin.language = Language::Kotlin;
    let found = ResolvedRef::new(&kotlin, "title", 0.9, ResolvedBy::ExactMatch);
    assert_eq!(
        retarget_swift_overload(found, &kotlin, &c).target_node_id,
        "title"
    );
}

const OUTBOX: &str = "final class Outbox {
    func describe() -> String { \"\" }
}
";

const EXT: &str = "extension Outbox {
    func describe(verbose: Bool) -> String {
        return describe()
    }
}
";

const EXT_PATH: &str = "Sources/Notifier/Ext.swift";

#[test]
fn a_call_moves_to_the_one_same_owner_overload_in_its_module() {
    let private = Some(Visibility::Private);
    // (files beside Ext.swift's `describe(verbose:)`, each holding an `Outbox::describe()` with its visibility; the
    // expected answer)
    let rows: [(&[(&str, Option<Visibility>)], &str); 5] = [
        (
            &[("Sources/Notifier/Outbox.swift", None)],
            "Sources/Notifier/Outbox.swift",
        ),
        (
            &[
                ("Sources/Notifier/Outbox.swift", None),
                ("Sources/Notifier/Other.swift", None),
            ],
            EXT_PATH,
        ),
        // Another module's, or no module's, sibling is another type's member.
        (&[("Plugins/Other/Outbox.swift", None)], EXT_PATH),
        (&[("Sources/Other/Outbox.swift", None)], EXT_PATH),
        // A `private` sibling is out of reach from another file.
        (&[("Sources/Notifier/Outbox.swift", private)], EXT_PATH),
    ];
    let mut wrong = Vec::new();
    for (files, want) in rows {
        let mut c = MemoryContext::default();
        c.add_file(EXT_PATH, EXT);
        let mut ext = node(
            EXT_PATH,
            NodeKind::Method,
            "describe",
            "Outbox::describe",
            EXT_PATH,
            Language::Swift,
            2,
        );
        ext.end_line = 4;
        c.add_node(ext);
        for (file, visibility) in files {
            c.add_file(file, OUTBOX);
            let mut sibling = node(
                file,
                NodeKind::Method,
                "describe",
                "Outbox::describe",
                file,
                Language::Swift,
                2,
            );
            sibling.visibility = *visibility;
            c.add_node(sibling);
        }
        let mut r = uref(
            EXT_PATH,
            "describe",
            EdgeKind::Calls.into(),
            EXT_PATH,
            Language::Swift,
            3,
        );
        r.column = 15;
        let found = ResolvedRef::new(&r, EXT_PATH, 0.7, ResolvedBy::ExactMatch);
        let got = retarget_swift_overload(found, &r, &c).target_node_id;
        if got != want {
            wrong.push(format!("siblings in {files:?}: got {got}, want {want}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
