use crate::done::xiu::render_done_11;
use crate::done::xiu::XiuOutcome::{self, ByReview, Diagnostic, Fail, Pass};
use crate::done::xiu::{XiuOwner, XiuVerdict};

fn verdict(id: &str, spec_line: &'static str, outcome: XiuOutcome, answer: &str, owner: XiuOwner) -> XiuVerdict {
    XiuVerdict { id: id.into(), spec_line, outcome, answer: answer.into(), owner }
}

fn zut_render_done_11() {
    let long_bar = format!("{}|zzz", "y".repeat(199));
    let verdicts = [
        verdict("A1-id", ":7", Pass, "src/shapes.rs::Circle", XiuOwner::Symbol),
        verdict("A4-accepted", ":18; server rule 38", Fail, "a|b\nc", XiuOwner::Changed),
        verdict("N-names", ":5", ByReview, "note", XiuOwner::Nobody),
        verdict("W1-tree", ":43", Fail, &long_bar, XiuOwner::Writes),
        verdict("A2-hash", ":5", Fail, &"é".repeat(201), XiuOwner::SymbolsIn),
        verdict("D-index-writes", "diagnostic", Diagnostic, "index unchanged by the read calls", XiuOwner::IndexWrites),
    ];
    let want = format!(
        "# Done 11: the Xiu contract (SPEC-ting-xiu.md)\n\nRun: tessera 0.9.1\n\n\
         | Requirement | Spec | Result | Answer | Owner |\n|---|---|---|---|---|\n\
         | A1-id | :7 | PASS | src/shapes.rs::Circle |  |\n\
         | A4-accepted | :18; server rule 38 | FAIL | a\\|b c | tools, crates/tool-changed/src/handlers/xiu_changed/answer_changed.rs:27 |\n\
         | N-names | :5 | by review | note |  |\n\
         | W1-tree | :43 | FAIL | {}\\| | tools, the read call the answer names (handlers registered at \
         crates/cli/src/registry/tool_registry.rs:138-210); sync if a builder write |\n\
         | A2-hash | :5 | FAIL | {} | tools, crates/tool-symbol/src/handlers/xiu_symbol/answer_symbols_in.rs:24 |\n\
         | D-index-writes | diagnostic | diagnostic | index unchanged by the read calls | sync \
         (crates/index/src/engine/sync_repo_tests.rs:183 rit_an_unchanged_tree_does_no_work; the first served call on \
         an unedited, current project) |\n\
         \ndone-11: judged 5 requirements plus 1 diagnostic: 1 PASS, 3 FAIL, 1 by review\n",
        "y".repeat(199),
        "é".repeat(200),
    );
    assert_eq!(render_done_11("tessera 0.9.1", &verdicts), want);
}

case_table! {
    zut_render_done_11,
}
