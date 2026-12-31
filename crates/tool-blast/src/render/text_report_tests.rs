// codechi:test zit
use super::text_report;
use crate::blast::OutsideFocus;
use crate::test_support::{hit, module, report};
#[test]
fn empty_report_is_exact() {
    assert_eq!(text_report(&report()), "blast radius — HEAD (full closure)\n  changed: 0 files in 0 areas, 0 seed symbols\n  impacted: 0 symbols in 0 areas\n\nno indexed dependents outside the changed files themselves\n");
}
#[test]
fn outside_focus_and_questionable_lines_are_printed() {
    let mut r = report();
    let mut h = hit("x", "other/a.rs");
    h.questionable = true;
    r.impacted.push(h.clone());
    r.outside_focus = Some(OutsideFocus {
        dirs: "src".into(),
        count: 1,
        modules: vec![module("other", vec![h])],
    });
    let text = text_report(&r);
    assert!(text.contains("no indexed dependents inside this session's focus (src)"));
    assert!(text.contains("## Outside focus (1)\n\nother — 1 symbol in 1 file\n  calls ← x (other/a.rs:L1-L2) [depth 1] [questionable]"));
    assert!(
        text.contains("1 dependent reached only through name-matched calls is marked questionable")
    );
}
#[test]
fn module_list_caps_at_twenty_five() {
    let mut r = report();
    r.modules.push(module(
        "lib",
        (0..26).map(|i| hit(&format!("s{i}"), "lib/a.rs")).collect(),
    ));
    let text = text_report(&r);
    assert_eq!(text.matches("  calls ←").count(), 25);
    assert!(text.contains("  …1 more symbol"));
}
