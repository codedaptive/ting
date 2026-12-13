use crate::test_support::{hit, module, report};
use tool_blast_radius::OutsideFocus;
use tool_blast_render::text_report;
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
    assert!(text.contains(
        "## Outside focus (1)\n\nother — 1 symbol in 1 file\n  calls ← x (other/a.rs:L1-L2) [depth 1] [questionable]"
    ));
    assert!(text.contains("1 dependent reached only through name-matched calls is marked questionable"));
}
#[test]
fn module_list_caps_at_twenty_five() {
    let mut r = report();
    r.modules.push(module(
        "lib",
        (0..26).map(|i| hit(&format!("s{i}"), "lib/a.rs")).collect(),
    ));
    r.depth = Some(3);
    r.test_modules.push(module("tests", vec![hit("test", "tests/one.rs")]));
    let text = text_report(&r);
    assert!(text.contains("depth 3"));
    assert!(text.contains("1 test suite also references this code"));
    assert!(text.ends_with('\n') && !text.ends_with("\n\n"));
    assert_eq!(text.matches("  calls ←").count(), 25);
    assert!(text.contains("  …1 more symbol"));
}
