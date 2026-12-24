//! The Done 7 check's Rust step (SPEC-ting-server rule 39, every command asks the one server): bin/done-7.sh
//! runs it once as `ccjin run --live tessera-parity-done-7` on the evidence it gathered.
//!
//! Ignored so the plain test run never needs a harness run's evidence. It reads done/served/commands.tsv
//! (read_commands). When `PARITY_DONE_7_NOT_RUN` is set and not empty, the control and every row are NOT RUN with
//! that reason and no evidence is read. Otherwise `PARITY_DONE_7_EVIDENCE` names the evidence folder: the control is
//! judged from `control/plain.code` and `control/sandboxed.code` (judge_control), a `not-run` row is NOT RUN with
//! its reason, and every other row from `<id>/plain.{out,err,code}` and `<id>/sandboxed.{out,err,code}`
//! (judge_command). It prints the verdicts, control first, then the rows in file order (render_verdicts), whose last
//! line `done-7: judged <a> answers, <p> PASS, <f> FAIL, <n> NOT RUN` the script takes as proof the step ran, and
//! writes them to `PARITY_DONE_7_VERDICT` when that is set. It panics on an input error before the summary (no
//! evidence folder named, a missing or unreadable evidence file, a commands.tsv it cannot read); after writing and
//! printing, it fails when any verdict is a FAIL.

#[cfg(test)]
mod entry {
    use std::fs;
    use std::path::{Path, PathBuf};

    use crate::done::served::judge_command::command_owner;
    use crate::done::served::judge_control::CONTROL_OWNER;
    use crate::done::served::{
        judge_command, judge_control, judge_routing, read_commands, CommandClass, CommandRow, RoutingEvidence, SideRun,
    };
    use crate::done::{fail_judged, render_verdicts, RuleOutcome, RuleVerdict};

    /// The file's text; a byte that is not UTF-8 is replaced, since a run's output is only compared and quoted.
    fn read(path: &Path) -> String {
        let bytes = fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        String::from_utf8_lossy(&bytes).into_owned()
    }

    /// The decimal exit code in the file.
    fn code(path: &Path) -> i32 {
        let text = read(path);
        text.trim().parse().unwrap_or_else(|e| panic!("{}: {e}: {text:?}", path.display()))
    }

    /// The side `name` (`plain` or `sandboxed`) recorded in `dir`.
    fn side(dir: &Path, name: &str) -> SideRun {
        SideRun {
            code: code(&dir.join(format!("{name}.code"))),
            stdout: read(&dir.join(format!("{name}.out"))),
            stderr: read(&dir.join(format!("{name}.err"))),
        }
    }

    fn not_run(answer: &str, owner: String, why: &str) -> RuleVerdict {
        RuleVerdict { rule: 39, answer: answer.to_string(), line: None, outcome: RuleOutcome::NotRun(why.into()), owner }
    }

    fn routing(dir: &Path, name: &str) -> RoutingEvidence {
        let lock = dir.join(format!("{name}.lock"));
        RoutingEvidence {
            before: read(&dir.join(format!("{name}.before"))),
            after: read(&dir.join(format!("{name}.after"))),
            lock: lock.exists().then(|| read(&lock)),
        }
    }

    fn judged(rows: &[CommandRow], evidence: &Path) -> Vec<RuleVerdict> {
        let control = evidence.join("control");
        let mut verdicts =
            vec![judge_control(code(&control.join("plain.code")), code(&control.join("sandboxed.code")))];
        verdicts.extend(rows.iter().map(|row| match row.class {
            CommandClass::NotRun => {
                not_run(&row.id, command_owner(&row.site), row.reason.as_deref().unwrap_or_default())
            }
            _ if matches!(row.word.as_str(), "builder" | "worker") => {
                let dir = evidence.join(&row.id);
                judge_routing(
                    row,
                    (&side(&dir, "plain"), &routing(&dir, "plain")),
                    (&side(&dir, "sandboxed"), &routing(&dir, "sandboxed")),
                )
            }
            _ => {
                let dir = evidence.join(&row.id);
                judge_command(row, &side(&dir, "plain"), &side(&dir, "sandboxed"))
            }
        }));
        verdicts
    }

    #[test]
    #[ignore = "a harness step: bin/done-7.sh runs it once"]
    fn harness_done_7() {
        let commands = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity/done/served/commands.tsv");
        let rows = read_commands(&read(&commands)).unwrap_or_else(|e| panic!("{}: {e}", commands.display()));
        let verdicts = match std::env::var("PARITY_DONE_7_NOT_RUN").ok().filter(|why| !why.is_empty()) {
            Some(why) => [not_run("control", CONTROL_OWNER.to_string(), &why)]
                .into_iter()
                .chain(rows.iter().map(|row| not_run(&row.id, command_owner(&row.site), &why)))
                .collect(),
            None => {
                let evidence = PathBuf::from(std::env::var("PARITY_DONE_7_EVIDENCE").expect(
                    "PARITY_DONE_7_EVIDENCE is not set: it names the evidence folder bin/done-7.sh wrote",
                ));
                judged(&rows, &evidence)
            }
        };
        let report = render_verdicts(7, &verdicts);
        print!("{report}");
        if let Ok(path) = std::env::var("PARITY_DONE_7_VERDICT") {
            fs::write(&path, &report).unwrap_or_else(|e| panic!("{path}: {e}"));
        }
        fail_judged("done-7", verdicts.iter().filter(|v| matches!(v.outcome, RuleOutcome::Fail(_))).count());
    }
}
