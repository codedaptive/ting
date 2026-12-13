use std::collections::BTreeMap;

use crate::done::overlay::judge_base_untouched;

fn stamps(rows: &[(&str, &str, &str)]) -> BTreeMap<String, (String, String)> {
    rows.iter().map(|(path, at, hash)| (path.to_string(), (at.to_string(), hash.to_string()))).collect()
}

fn zut_judge_base_untouched() {
    let init = stamps(&[("src/m1.rs", "1", "a"), ("src/m2.rs", "1", "b"), ("src/m3.rs", "1", "c")]);
    for (case, init, before, pass, evidence) in [
        ("the base's rows unchanged since init", init.clone(), init.clone(), true,
            "3 base file rows after init; restamped since: []"),
        ("a row restamped, a hash changed and a row added since init", init.clone(),
            stamps(&[("src/m1.rs", "2", "a"), ("src/m2.rs", "1", "x"), ("src/m3.rs", "1", "c"), ("src/new.rs", "2", "d")]),
            false, "3 base file rows after init; restamped since: [\"src/m1.rs\", \"src/m2.rs\", \"src/new.rs\"]"),
        ("a row gone since init", init.clone(), stamps(&[("src/m1.rs", "1", "a"), ("src/m2.rs", "1", "b")]), false,
            "3 base file rows after init; restamped since: [\"src/m3.rs\"]"),
        ("no rows read after init", stamps(&[]), stamps(&[]), false, "no base file rows read after init"),
    ] {
        let got = judge_base_untouched(&init, &before);
        assert_eq!(
            (got.id.as_str(), got.pass, got.evidence.as_str(), got.owner.as_str(), got.site.as_str()),
            ("6a3", pass, evidence, "sync", "crates/index/src/overlay/build_overlay.rs:35"),
            "{case}"
        );
    }
}

case_table! {
    zut_judge_base_untouched,
}
