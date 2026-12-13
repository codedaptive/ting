use std::collections::BTreeMap;

use crate::done::overlay::judge_fold;

fn stamps(rows: &[(&str, &str, &str)]) -> BTreeMap<String, (String, String)> {
    rows.iter().map(|(path, at, hash)| (path.to_string(), (at.to_string(), hash.to_string()))).collect()
}

fn meta(rows: &[(&str, &str)]) -> BTreeMap<String, String> {
    rows.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

fn zut_judge_fold() {
    let before = stamps(&[("src/m1.rs", "1", "a"), ("src/m2.rs", "1", "b"), ("src/m3.rs", "1", "c")]);
    let landed = vec!["src/added.rs".to_string(), "src/m1.rs".to_string(), "src/m3.rs".to_string()];
    for (case, after, meta_after, want) in [
        ("only the landed files, the head recorded, the fold row cleared",
            stamps(&[("src/added.rs", "2", "d"), ("src/m1.rs", "2", "e"), ("src/m2.rs", "1", "b")]),
            meta(&[("indexed_at_commit", "8f8a"), ("index_state", "complete"), ("fold_in_under_way", "")]),
            [(true, "indexed_at_commit \"8f8a\", landed head \"8f8a\""),
                (true, "3 paths restamped for 3 landed; extra []; missing []"),
                (true, "fold_in_under_way \"\"")]),
        ("only the landed files, the head recorded, no fold row: no fold ran",
            stamps(&[("src/added.rs", "2", "d"), ("src/m1.rs", "2", "e"), ("src/m2.rs", "1", "b")]),
            meta(&[("indexed_at_commit", "8f8a"), ("index_state", "complete")]),
            [(true, "indexed_at_commit \"8f8a\", landed head \"8f8a\""),
                (true, "3 paths restamped for 3 landed; extra []; missing []"),
                (false, "fold_in_under_way absent: no fold ran")]),
        ("an unlanded file restamped, a landed one not, no head, a fold under way",
            stamps(&[("src/added.rs", "2", "d"), ("src/m1.rs", "2", "e"), ("src/m2.rs", "2", "b"), ("src/m3.rs", "1", "c")]),
            meta(&[("indexed_at_commit", ""), ("fold_in_under_way", "{\"from\":\"77aa\",\"paths\":[\"src/m1.rs\"]}")]),
            [(false, "indexed_at_commit \"\", landed head \"8f8a\""),
                (false, "3 paths restamped for 3 landed; extra [\"src/m2.rs\"]; missing [\"src/m3.rs\"]"),
                (false, "fold_in_under_way \"{\\\"from\\\":\\\"77aa\\\",\\\"paths\\\":[\\\"src/m1.rs\\\"]}\"")]),
    ] {
        let got = judge_fold(&before, &after, &landed, "8f8a", &meta_after);
        let got: Vec<_> = got.iter().map(|a| (a.id.as_str(), a.pass, a.evidence.as_str(), a.owner.as_str(), a.site.as_str())).collect();
        let site = "crates/index/src/overlay/fold_in.rs:56";
        let want: Vec<_> =
            ["6c1", "6c2", "6c3"].into_iter().zip(want).map(|(id, (pass, evidence))| (id, pass, evidence, "sync", site)).collect();
        assert_eq!(got, want, "{case}");
    }
}

case_table! {
    zut_judge_fold,
}
