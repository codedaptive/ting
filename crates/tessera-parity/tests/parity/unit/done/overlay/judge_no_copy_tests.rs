use ::store_location::DATABASE_FILENAME as DB;

use crate::done::overlay::{judge_no_copy, StateFile};

fn file(name: &str, sha256: &str) -> StateFile {
    StateFile { name: name.into(), size: 10, sha256: sha256.into() }
}

fn zut_judge_no_copy() {
    let base = [file(".gitignore", "g0"), file(DB, "b1"), file("ccting-search.db", "s1")];
    for (case, overlay, kind, pass, evidence) in [
        ("its own db, kind overlay", vec![file(DB, "o1")], "overlay", true,
            format!("overlay state [{DB}], layer_kind \"overlay\"; copies of a base file []; search sidecars []")),
        ("a base file's content under another name", vec![file(DB, "o1"), file("copy.db", "b1")], "overlay",
            false, format!("overlay state [{DB}, copy.db], layer_kind \"overlay\"; copies of a base file [copy.db]; \
                            search sidecars []")),
        ("a ccting search sidecar of its own", vec![file(DB, "o1"), file("ccting-search.db", "o3")],
            "overlay", false, format!("overlay state [{DB}, ccting-search.db], layer_kind \"overlay\"; copies of a \
                                       base file []; search sidecars [ccting-search.db]")),
        ("a ccting search delta of its own", vec![file(DB, "o1"), file("ccting-search-delta.db", "o4")],
            "overlay", false, format!("overlay state [{DB}, ccting-search-delta.db], layer_kind \"overlay\"; copies \
                                       of a base file []; search sidecars [ccting-search-delta.db]")),
        ("a ccting search base of its own", vec![file(DB, "o1"), file("ccting-search-base-ab12.db", "o5")],
            "overlay", false, format!("overlay state [{DB}, ccting-search-base-ab12.db], layer_kind \"overlay\"; \
                                       copies of a base file []; search sidecars [ccting-search-base-ab12.db]")),
        ("a db that is not an overlay", vec![file(DB, "o1")], "", false,
            format!("overlay state [{DB}], layer_kind \"\"; copies of a base file []; search sidecars []")),
    ] {
        let got = judge_no_copy(&base, &overlay, kind);
        assert_eq!((got.id.as_str(), got.pass, got.evidence.as_str()), ("6a1", pass, evidence.as_str()), "{case}");
        assert_eq!((got.owner.as_str(), got.site.as_str()), ("sync", "crates/index/src/overlay/build_overlay.rs:35"), "{case}");
    }
}

case_table! {
    zut_judge_no_copy,
}
