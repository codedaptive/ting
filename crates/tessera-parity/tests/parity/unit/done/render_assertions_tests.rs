use crate::done::{render_assertions, Assertion};

fn assertion(id: &str, pass: bool, evidence: &str, owner: &str, site: &str) -> Assertion {
    Assertion { id: id.into(), pass, evidence: evidence.into(), owner: owner.into(), site: site.into() }
}

fn zut_render_assertions() {
    for (case, check, assertions, want) in [
        ("a pass hides owner and site", "done-6", vec![assertion("6a1", true, "no copy", "sync", "a.rs:1")],
            "done-6 6a1 PASS: no copy\ndone-6: judged 1 assertions, 0 failed\n"),
        ("a fail shows owner and site", "done-9",
            vec![assertion("9a", true, "0 failures", "", ""), assertion("9b2", false, "1 call", "sync", "b.rs:42")],
            "done-9 9a PASS: 0 failures\ndone-9 9b2 FAIL: 1 call [owner sync, b.rs:42]\n\
             done-9: judged 2 assertions, 1 failed\n"),
        ("empty list gives only the summary", "x", vec![], "x: judged 0 assertions, 0 failed\n"),
    ] {
        assert_eq!(render_assertions(check, &assertions), want, "{case}");
    }
}

case_table! {
    zut_render_assertions,
}
