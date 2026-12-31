// codechi:test zit
use super::split_report_by_focus;
use crate::test_support::{hit, module, report};

#[test]
fn none_prefixes_keep_all_modules_and_attach_empty_outside() {
    let mut r = report();
    r.modules.push(module("mixed", vec![hit("a", "src/a.rs")]));
    let got = split_report_by_focus(r.clone(), None, "all");
    assert_eq!(got.modules, r.modules);
    let outside = got.outside_focus.unwrap();
    assert_eq!(outside.dirs, "all");
    assert_eq!(outside.count, 0);
    assert!(outside.modules.is_empty());
}
#[test]
fn splits_symbols_on_whole_path_segments_and_recomputes_files() {
    let mut r = report();
    r.modules.push(module(
        "mixed",
        vec![
            hit("a", "src/a.rs"),
            hit("b", "srcx/b.rs"),
            hit("c", "other/c.rs"),
        ],
    ));
    r.test_modules
        .push(module("tests", vec![hit("t", "tests/t.rs")]));
    r.impacted = r.modules[0].symbols.clone();
    let got = split_report_by_focus(r.clone(), Some(&["src".into()]), "src");
    assert_eq!(got.modules[0].files, ["src/a.rs"]);
    assert_eq!(got.modules[0].label, "mixed");
    let outside = got.outside_focus.unwrap();
    assert_eq!(outside.count, 2);
    assert_eq!(outside.modules[0].files, ["other/c.rs", "srcx/b.rs"]);
    assert_eq!(got.impacted, r.impacted);
    assert_eq!(got.test_modules, r.test_modules);
}
