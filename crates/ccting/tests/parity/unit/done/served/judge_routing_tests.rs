// codechi:test zut
use crate::done::served::{judge_routing, CommandClass, CommandRow, RoutingEvidence, SideRun};
use crate::done::{RuleOutcome, RuleVerdict};

fn row(word: &str) -> CommandRow {
    CommandRow {
        id: word.into(),
        word: word.into(),
        class: if word == "builder" { CommandClass::Exit } else { CommandClass::Same },
        args: Vec::new(),
        stdin: None,
        expect: None,
        site: "crates/cli/src/run.rs:98".into(),
        reason: None,
    }
}

fn run(code: i32, stdout: &str) -> SideRun {
    SideRun { code, stdout: stdout.into(), stderr: String::new() }
}

fn evidence(before: &str, after: &str, lock: Option<&str>) -> RoutingEvidence {
    RoutingEvidence { before: before.into(), after: after.into(), lock: lock.map(Into::into) }
}

#[test]
fn zut_judge_routing() {
    let fail = |why: &str| RuleOutcome::Fail(why.into());
    let hashes = "abc123  .ccting/index.db\n";
    let changed = "def456  .ccting/index.db\n";
    let (ready41, ready42) = ("{\"op\":\"ready\",\"pid\":41}\n", "{\"op\":\"ready\",\"pid\":42}\n");
    let (lock41, lock42) = (Some("{\"pid\":41}\n"), Some("{\"pid\":42}\n"));
    let unrouted = || SideRun { code: 1, stdout: String::new(), stderr: "error: unknown command 'worker'\nusage\n".into() };
    let mut failed = Vec::new();
    for (case, word, plain, sandboxed, want) in [
        ("builder pass", "builder",
            (run(0, ready41), evidence(hashes, hashes, lock41)), (run(0, ready42), evidence(hashes, hashes, lock42)),
            RuleOutcome::Pass),
        ("worker pass with no lock", "worker",
            (run(0, ""), evidence(hashes, hashes, None)), (run(0, ""), evidence(hashes, hashes, None)), RuleOutcome::Pass),
        ("worker unrouted on both sides", "worker",
            (unrouted(), evidence(hashes, hashes, None)), (unrouted(), evidence(hashes, hashes, None)),
            fail("the plain worker exited 1, where a routed worker exits 0 on an empty stdin: error: unknown command 'worker'")),
        ("worker hash changed on plain", "worker",
            (run(0, ""), evidence(hashes, changed, None)), (run(0, ""), evidence(hashes, hashes, None)),
            fail("the fixture's index files hash differently after the plain worker run: it opened the index itself")),
        ("builder hash changed on sandboxed only", "builder",
            (run(0, ready41), evidence(hashes, hashes, lock41)), (run(0, ready42), evidence(hashes, changed, lock42)),
            fail("the fixture's index files hash differently after the sandboxed builder run: it opened the index itself")),
        ("builder pid mismatch", "builder",
            (run(0, ready41), evidence(hashes, hashes, Some("{\"pid\":7}"))), (run(0, ready42), evidence(hashes, hashes, lock42)),
            fail("the plain builder's ready line names pid 41, but builder.pid names 7")),
        ("builder no ready line", "builder",
            (run(0, "{\"op\":\"idle\",\"pid\":41}\n"), evidence(hashes, hashes, lock41)),
            (run(0, ready42), evidence(hashes, hashes, lock42)),
            fail("the plain builder printed no ready line naming its pid")),
        ("builder lock not sampled", "builder",
            (run(0, ready41), evidence(hashes, hashes, lock41)), (run(0, ready42), evidence(hashes, hashes, None)),
            fail("builder.pid was not sampled naming a pid while the sandboxed builder ran")),
        ("empty before", "worker",
            (run(0, ""), evidence("\n", "\n", None)), (run(0, ""), evidence(hashes, hashes, None)),
            fail("the plain worker run hashed no index file, so nothing shows it left the index alone")),
        ("judge_command failure wins", "builder",
            (run(0, ready41), evidence("", changed, None)), (run(2, ready42), evidence("", changed, None)),
            fail("exit 2 under the profile, 0 without it")),
    ] {
        let want = RuleVerdict {
            rule: 39,
            answer: word.into(),
            line: None,
            outcome: want,
            owner: "server crates/cli/src/run.rs:98".into(),
        };
        let judged = || judge_routing(&row(word), (&plain.0, &plain.1), (&sandboxed.0, &sandboxed.1));
        if std::panic::catch_unwind(|| assert_eq!(judged(), want, "{case}")).is_err() {
            failed.push(case);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
