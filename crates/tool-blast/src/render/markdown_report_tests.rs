// codechi:test rit
use super::markdown_report;
use crate::blast::{Area, AreaTests, OutsideFocus};
use crate::test_support::{hit, module, report};
use shared::PROGRAM_NAME;

#[test]
fn zut_empty_report_is_exact() {
    assert_eq!(markdown_report(&report()), format!("### blast radius\n\n**Nothing outside this diff depends on it.** 0 areas changed; no indexed dependents at full closure.\n\n\n<sub>`{PROGRAM_NAME} blast` · HEAD · full closure · 0 changed files</sub>\n"));
}
#[test]
fn exactly_sixty_symbols_has_no_further_line() {
    let mut r = report();
    r.modules.push(module(
        "lib",
        (0..60).map(|i| hit(&format!("s{i}"), "lib/a.rs")).collect(),
    ));
    let text = markdown_report(&r);
    assert_eq!(text.matches("- `lib/a.rs:L1-L2`").count(), 60);
    assert!(!text.contains("further symbol"));
}
#[test]
fn sixty_one_symbols_reports_one_omitted() {
    let mut r = report();
    r.modules.push(module(
        "lib",
        (0..61).map(|i| hit(&format!("s{i}"), "lib/a.rs")).collect(),
    ));
    let text = markdown_report(&r);
    assert_eq!(text.matches("- `lib/a.rs:L1-L2`").count(), 60);
    assert!(text.contains("…1 further symbol not listed."));
}
#[test]
fn seventh_module_is_folded_into_smaller_areas_row() {
    let mut r = report();
    r.modules = (0..7)
        .map(|i| module(&format!("area{i}"), vec![hit("a", "lib/a.rs")]))
        .collect();
    assert!(markdown_report(&r).contains("| _1 smaller area_ | 1 | area6 | see below |"));
}
fn area(unreached: Vec<String>) -> Area {
    Area {
        label: "src".into(),
        key: "src/".into(),
        files: vec!["src/a.rs".into()],
        seeds: 10,
        tests: AreaTests::Untested,
        test_files: vec![],
        changed_test_files: vec![],
        reached: 0,
        behavioural: 10,
        unreached,
        seed_names: vec![],
    }
}
#[test]
fn not_reached_names_cap_at_eight() {
    // render.ts:37, 196: eight names, then ", …N more".
    let mut r = report();
    r.areas
        .push(area((0..10).map(|i| format!("u{i}")).collect()));
    assert!(markdown_report(&r)
        .contains("\n  - not reached: `u0`, `u1`, `u2`, `u3`, `u4`, `u5`, `u6`, `u7`, …2 more\n"));
    let mut r = report();
    r.areas
        .push(area((0..8).map(|i| format!("u{i}")).collect()));
    assert!(markdown_report(&r)
        .contains("\n  - not reached: `u0`, `u1`, `u2`, `u3`, `u4`, `u5`, `u6`, `u7`\n"));
}
#[test]
fn test_suite_files_cap_at_twenty() {
    // render.ts:39, 211-212: twenty files sorted, then "- …N more".
    let mut r = report();
    r.test_modules.push(module(
        "tests",
        (0..22)
            .map(|i| hit(&format!("t{i}"), &format!("tests/t{i:02}.rs")))
            .collect(),
    ));
    let text = markdown_report(&r);
    assert!(text.contains("<summary>22 test suites also reference this code</summary>"));
    assert!(text.contains("- `tests/t19.rs`\n- …2 more\n"));
    assert!(!text.contains("tests/t20.rs"));
}
#[test]
fn caveat_lines_name_five_paths() {
    // render.ts:41, 258: five paths named, the count over all of them.
    let mut r = report();
    r.deleted = (1..=7).map(|i| format!("d{i}.rs")).collect();
    assert!(markdown_report(&r)
        .contains("⚠️ 7 deleted files (d1.rs, d2.rs, d3.rs, d4.rs, d5.rs) — their dependents"));
}
#[test]
fn questionable_outside_focus_and_caveats_are_visible() {
    let mut r = report();
    let mut h = hit("x", "other/a.rs");
    h.questionable = true;
    r.impacted.push(h.clone());
    r.deleted.push("gone.rs".into());
    r.unindexed.push("new.xyz".into());
    r.outside_focus = Some(OutsideFocus {
        dirs: "src".into(),
        count: 1,
        modules: vec![module("other", vec![h])],
    });
    let text = markdown_report(&r);
    assert!(text.contains("## Outside focus (1)"));
    assert!(text.contains("x (calls, depth 1, questionable)"));
    assert!(
        text.contains("1 dependent reached only through name-matched calls is marked questionable")
    );
    assert!(text.contains("1 deleted file (gone.rs)"));
    assert!(text.contains("1 changed file not in the graph (new.xyz)"));
}
