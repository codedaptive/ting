use crate::done::RuleOutcome::{self, Fail, NotRun, Pass};
use crate::done::uncertainty::judge_confidence_doc;

/// Rule 51: `docs/lanes/resolve.md` lists each value the index records with the method and case that give it, and
/// says the score is not a probability. With the values not read, a sound document is NOT RUN. A row's FAIL or NOT
/// RUN text is a part the verdict's text contains.
fn zut_judge_confidence_doc() {
    let doc = |words: &str, rows: &str| {
        format!(
            "# Resolve\n\n## Confidence values\n\n{words}\n\n| # | Value | Method | Case | Rust file:line |\n\
             |---|---|---|---|---|\n{rows}\n## Next\n| 9 | 2.0 | x | y | z |\n"
        )
    };
    let words = "The score ranks edges. It is not a probability and is not calibrated.";
    let rows = "| 1 | 0.9 | Import | named import | a.rs:1 |\n| 2 | 0.7 / 0.4 | EM | name match | b.rs:2 |\n\
        | 3 | 0.95; 0.9 ×2 | Framework | routes | c.rs:3 |\n| 4 | rule | — | the higher wins | d.rs:4 |";
    let fail = |part: &str| Fail(part.to_string());
    for (case, text, recorded, want) in [
        ("listed and said; the row past the section is not read", doc(words, rows), vec!["0.4", "0.7", "0.9", "0.95"], (None, Pass)),
        ("a recorded value not listed", doc(words, rows), vec!["0.4", "0.65"], (Some(3), fail("confidence 0.65, which"))),
        (
            "every unlisted value named",
            doc(words, rows),
            vec!["0.3", "0.65", "0.9", "high"],
            (Some(3), fail("the index records confidence 0.3, 0.65, high, which the table does not list")),
        ),
        (
            "the values not read",
            doc(words, rows),
            vec![],
            (None, NotRun("the index's confidence values were not read".to_string())),
        ),
        ("no denial", doc("The score ranks edges.", rows), vec![], (Some(3), fail("not a probability"))),
        ("a value row without its method", doc(words, "| 1 | 0.9 | — | case | a.rs:1 |"), vec!["0.9"], (Some(9), fail("a row lacks"))),
        ("a score above 1", doc(words, "| 1 | 1.5 | Import | case | a.rs:1 |"), vec!["0.9"], (Some(9), fail("a row lacks"))),
        ("only rule rows", doc(words, "| 4 | rule | — | the higher wins | d.rs:4 |"), vec!["0.9"], (Some(7), fail("no value"))),
        ("no section", "# Resolve\n".to_string(), vec!["0.9"], (None, fail("no `## Confidence values` section"))),
    ] {
        let verdict = judge_confidence_doc(&text, &recorded);
        assert_eq!((verdict.rule, verdict.answer.as_str(), verdict.line), (51, "docs/lanes/resolve.md", want.0), "{case}");
        let owner = if case == "no section" { "resolve docs/lanes/resolve.md" } else { "resolve docs/lanes/resolve.md:3" };
        assert_eq!(verdict.owner, owner, "{case}");
        let found = match (&want.1, &verdict.outcome) {
            (Pass, got) => got == &RuleOutcome::Pass,
            (Fail(part), Fail(got)) | (NotRun(part), NotRun(got)) => got.contains(part.as_str()),
            _ => false,
        };
        assert!(found, "{case}: {verdict:?}");
    }
}

case_table! {
    zut_judge_confidence_doc,
}
