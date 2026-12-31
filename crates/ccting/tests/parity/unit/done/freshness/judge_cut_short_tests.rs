// codechi:test zut
use crate::done::RuleOutcome;
use crate::done::freshness::{judge_cut_short, CaseFiles};

const HEAD: &str = "4e076e80da2779acfb84086b17f6173b0df5568e";
/// The cold build's answer when the kill cut it short.
const KILLED_INDEX: &str = "Indexing 812 files\n--- stderr ---\nerror: child ended by SIGKILL\n--- exit 2 ---\n";

/// An expected outcome: PASS, or FAIL or NOT RUN with the words its reason starts with.
#[derive(Debug, Clone, Copy)]
enum Want {
    Pass,
    Fail(&'static str),
    NotRun(&'static str),
}

/// The case: facts.tsv's `facts`, the build's answer `index` (none when None), and both callers steps answering
/// `callers`.
fn case(facts: &[(&str, &str)], index: Option<&str>, callers: &str) -> CaseFiles {
    let steps = [("callers-text", Some(callers)), ("callers-json", Some(callers)), ("index", index)];
    CaseFiles {
        case: "cut-short".into(),
        steps: steps.into_iter().filter_map(|(step, text)| Some((step.to_string(), text?.to_string()))).collect(),
        facts: facts.iter().map(|(key, value)| (key.to_string(), value.to_string())).collect(),
    }
}

/// The case as scripted (killed, the build exited 2 naming the SIGKILL, `head` named), callers answering with `foot`.
fn killed(foot: &str) -> CaseFiles {
    let callers = format!("- a (method) - a.swift:3\n\n{foot}\n--- exit 0 ---\n");
    case(&[("killed", "yes"), ("head", HEAD)], Some(KILLED_INDEX), &callers)
}

#[test]
fn zut_judge_cut_short() {
    let incomplete = "May be missing edges: the index's last build or sync did not finish, and a sync is finishing it: 1 reference waits for resolution";
    let both = |want: Want| vec![("case/cut-short/callers-text", want), ("case/cut-short/callers-json", want)];
    for (name, case, expected) in [
        ("spec: incomplete-index from the half-built index", killed(&format!("{incomplete}\nIndex: no revision write 0")), both(Want::Pass)),
        (
            "spec rule 46 (#31303): the named incomplete-index from the half-built index",
            killed("May be missing edges: the index's last build or sync did not finish in /r, and a sync is finishing it\nIndex: no revision write 0"),
            both(Want::Pass),
        ),
        ("incomplete-index at write 0 with HEAD recorded", killed(&format!("{incomplete}\nIndex: 4e076e8 write 0")), both(Want::Pass)),
        (
            "incomplete-index past write 0",
            killed(&format!("{incomplete}\nIndex: 4e076e8 write 1")),
            both(Want::Fail("gives `incomplete-index` at 4e076e8 write 1")),
        ),
        (
            "incomplete-index at another revision",
            killed(&format!("{incomplete}\nIndex: 1234567 write 0")),
            both(Want::Fail("gives `incomplete-index` at 1234567 write 0")),
        ),
        ("a job finished after the kill: the last finished state", killed("Complete.\nIndex: 4e076e8 write 1"), both(Want::Pass)),
        (
            "a half-built index answered as finished",
            killed("Complete.\nIndex: no revision write 0"),
            both(Want::Fail("a half-built index answered as finished")),
        ),
        (
            "finished at another revision",
            killed("Complete.\nIndex: 1234567 write 1"),
            both(Want::Fail("names 1234567 write 1: not the last finished state")),
        ),
        ("finished at no revision", killed("Complete.\nIndex: no revision write 1"), both(Want::Fail("names no revision write 1"))),
        ("no state named", killed("Complete."), both(Want::Fail("names no index state"))),
        (
            "the kill could not be made",
            case(&[("killed", "no"), ("why", "the build may have finished first"), ("head", HEAD)], Some(KILLED_INDEX), ""),
            vec![("case/cut-short/index", Want::NotRun("the build could not be cut short: the build may have finished first"))],
        ),
        (
            "the build finished before the kill",
            case(&[("killed", "yes"), ("head", HEAD)], Some("Indexed 812 files\n--- exit 0 ---\n"), ""),
            vec![("case/cut-short/index", Want::NotRun("the build finished before the kill"))],
        ),
        (
            "exit 2 without the SIGKILL",
            case(&[("killed", "yes"), ("head", HEAD)], Some("--- stderr ---\nerror: no such corpus\n--- exit 2 ---\n"), ""),
            vec![("case/cut-short/index", Want::NotRun("the build exited 2, not 2 with `child ended by SIGKILL`"))],
        ),
        (
            "another exit",
            case(&[("killed", "yes"), ("head", HEAD)], Some("--- stderr ---\nerror: child ended by SIGKILL\n--- exit 137 ---\n"), ""),
            vec![("case/cut-short/index", Want::NotRun("the build exited 137"))],
        ),
        (
            "no index answer",
            case(&[("killed", "yes"), ("head", HEAD)], None, ""),
            vec![("case/cut-short/index", Want::NotRun("the case wrote no `index` answer"))],
        ),
        (
            "no head fact",
            case(&[("killed", "yes")], Some(KILLED_INDEX), ""),
            vec![("case/cut-short/facts", Want::NotRun("facts.tsv lacks head"))],
        ),
    ] {
        let got: Vec<_> = judge_cut_short(&case)
            .into_iter()
            .map(|verdict| {
                assert_eq!(verdict.rule, 56, "{name}");
                (verdict.answer, verdict.outcome)
            })
            .collect();
        assert_eq!(got.len(), expected.len(), "{name}: {got:?}");
        for ((answer, outcome), (want_answer, want)) in got.iter().zip(expected) {
            assert_eq!(answer, want_answer, "{name}");
            match (outcome, want) {
                (RuleOutcome::Pass, Want::Pass) => {}
                (RuleOutcome::Fail(why), Want::Fail(words)) | (RuleOutcome::NotRun(why), Want::NotRun(words)) => {
                    assert!(why.starts_with(words), "{name}: {why}")
                }
                (got, want) => panic!("{name}: {answer}: outcome {got:?}, expected {want:?}"),
            }
        }
    }
}
