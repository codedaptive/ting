use ::store_location::DATABASE_FILENAME as DB;

use crate::done::served::{judge_command, CommandClass, CommandRow, SideRun};
use crate::done::{RuleOutcome, RuleVerdict};

fn row(class: CommandClass, expect: Option<&str>) -> CommandRow {
    CommandRow {
        id: "query".into(),
        word: "query".into(),
        class,
        args: vec!["alpha".into()],
        stdin: None,
        expect: expect.map(Into::into),
        site: "crates/cli/src/run.rs:103".into(),
        reason: None,
    }
}

fn run(code: i32, stdout: &str, stderr: &str) -> SideRun {
    SideRun { code, stdout: stdout.into(), stderr: stderr.into() }
}

fn zut_judge_command() {
    use CommandClass::{Exit, Fresh, Same};
    let fail = |why: &str| RuleOutcome::Fail(why.into());
    let answer = "src/a.rs:1 alpha\nsrc/a.rs:2 beta\n";
    let mut failed = Vec::new();
    for (case, class, expect, plain, sandboxed, want) in [
        ("same answer", Same, Some("src/a.rs:1"), run(0, answer, ""), run(0, answer, ""), RuleOutcome::Pass),
        ("pretty JSON accepted", Same, Some("\"accepted\":[\"src/a.rs\"]"),
            run(0, "{\n  \"accepted\": [\n    \"src/a.rs\"\n  ]\n}\n", ""),
            run(0, "{\n  \"accepted\": [\n    \"src/a.rs\"\n  ]\n}\n", ""), RuleOutcome::Pass),
        ("compact JSON parses", Same, Some("\"parses\":true"),
            run(0, "{\"parses\":true}\n", ""), run(0, "{\"parses\":true}\n", ""), RuleOutcome::Pass),
        ("expected text missing from the plain answer", Same, Some("gamma"), run(0, answer, ""), run(1, "", "denied"),
            RuleOutcome::NotRun("the unsandboxed answer does not hold `gamma`, so the command did not reach the index and \
                the sandbox proves nothing".into())),
        ("denied, any case", Same, None, run(0, answer, ""), run(0, answer, "warn: x\n  Error: Operation Not Permitted (os error 1)  \n"),
            fail("the CLI process was denied the index: `Error: Operation Not Permitted (os error 1)`")),
        ("permission denied on an exit row", Exit, None, run(0, "a", ""), run(0, "b", &format!("open .ccting/{DB}: permission denied\n")),
            fail(&format!("the CLI process was denied the index: `open .ccting/{DB}: permission denied`"))),
        ("exit codes differ", Fresh, None, run(0, "", ""), run(1, "", "other failure\n"), fail("exit 1 under the profile, 0 without it")),
        ("stdout differs at line 2", Same, None, run(0, answer, ""), run(0, "src/a.rs:1 alpha\nsrc/a.rs:9 zeta\n", ""),
            fail("stdout differs from the unsandboxed answer at line 2: `src/a.rs:9 zeta`")),
        ("sandboxed stdout ends early", Same, None, run(0, answer, ""), run(0, "", ""),
            fail("stdout differs from the unsandboxed answer at line 1: ``")),
        ("sandboxed stdout lacks the last newline", Same, None, run(0, "x\n", ""), run(0, "x", ""),
            fail("stdout differs from the unsandboxed answer at line 2: `(end)`")),
        ("exit row with different stdout", Exit, None, run(0, "pid 1\n", ""), run(0, "pid 2\n", ""), RuleOutcome::Pass),
        ("fresh row with different stdout", Fresh, None, run(3, "a", ""), run(3, "b", ""), RuleOutcome::Pass),
    ] {
        let want = RuleVerdict {
            rule: 39,
            answer: "query".into(),
            line: None,
            outcome: want,
            owner: "server crates/cli/src/run.rs:103".into(),
        };
        if std::panic::catch_unwind(|| assert_eq!(judge_command(&row(class, expect), &plain, &sandboxed), want, "{case}")).is_err() {
            failed.push(case);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

case_table! {
    zut_judge_command,
}
