use super::done_xiu_support::answers;
use crate::done::xiu::judge_cli_forms;
use crate::done::xiu::XiuOutcome::{Fail, Pass};
use crate::done::xiu::XiuOwner;

fn zut_judge_cli_forms() {
    let mut set = answers(
        &[
            ("cli.symbol.exit", "0"),
            ("cli.symbols-in.exit", "0"),
            ("cli.parse-check.exit", "2"),
            ("cli.references.exit", "1"),
        ],
        &[],
        &[],
    );
    for (name, out, err) in [
        ("symbol", "{\"id\":\"src/shapes.rs::make_circle\"}\n", ""),
        ("symbols-in", "[1]", "warning: slow\nsecond line"),
        ("parse-check", r#"{"parses":true}"#, "error: no stdin"),
        ("references", "", "error: unknown command 'references'"),
    ] {
        set.cli.insert(name.into(), out.into());
        set.cli_err.insert(name.into(), err.into());
    }
    let verdicts = judge_cli_forms(&set);
    let want = [
        ("A1-cli", Pass, "exit 0: {\"id\":\"src/shapes.rs::make_circle\"}; stderr: "),
        ("A2-cli", Fail, "exit 0: [1]; stderr: warning: slow"),
        ("A3-cli", Fail, "exit 2: {\"parses\":true}; stderr: error: no stdin"),
        ("A4-cli", Fail, "no fact cli.changed.exit"),
        ("B1-cli", Fail, "exit 1: ; stderr: error: unknown command 'references'"),
    ];
    for (verdict, (id, outcome, answer)) in verdicts.iter().zip(want) {
        assert_eq!((verdict.id.as_str(), verdict.outcome, verdict.answer.as_str()), (id, outcome, answer));
    }
    assert_eq!(verdicts.len(), 10);
    assert!(verdicts.iter().all(|verdict| verdict.spec_line == ":5" && verdict.owner == XiuOwner::Cli));
}

case_table! {
    zut_judge_cli_forms,
}
