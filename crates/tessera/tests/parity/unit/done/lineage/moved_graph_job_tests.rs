// codechi:test zut
use crate::done::lineage::moved_graph_job;
use crate::done::RuleOutcome::{Fail, Pass};

#[test]
fn moved_graph_job_rows() {
    let start = "t job start prepare-graph /r/.git\n";
    let end = "t job end prepare-graph /r/.git ok\n";
    let mut failed = Vec::new();
    for (name, log, root, wait, want) in [
        ("pass", format!("{start}{end}"), "/r/.git", "", (Pass, Pass)),
        ("missing root", format!("{start}{end}"), "", "", (Fail("missing parent_moves_root".into()), Fail("missing parent_moves_root".into()))),
        ("no start", String::new(), "/r/.git", "", (Fail("no prepare-graph job start on /r/.git after the parent commit".into()), Fail("no prepare-graph job start on /r/.git to end".into()))),
        ("two starts", format!("{start}{start}{end}"), "/r/.git", "", (Fail("2 prepare-graph job starts on /r/.git after the parent commit, want 1".into()), Pass)),
        ("other root ignored", "t job start prepare-graph /r/.git-other\nt job end prepare-graph /r/.git-other ok\n".into(), "/r/.git", "", (Fail("no prepare-graph job start on /r/.git after the parent commit".into()), Fail("no prepare-graph job start on /r/.git to end".into()))),
        ("end failed", format!("{start}t job end prepare-graph /r/.git failed: boom\n"), "/r/.git", "", (Pass, Fail("prepare-graph job end on /r/.git: failed: boom".into()))),
        ("first end decides", format!("{start}t job end prepare-graph /r/.git failed:   boom\n{end}"), "/r/.git", "", (Pass, Fail("prepare-graph job end on /r/.git: failed: boom".into()))),
        ("no end", start.into(), "/r/.git", "", (Pass, Fail("no prepare-graph job end on /r/.git after its start".into()))),
        ("end before start", format!("{end}{start}"), "/r/.git", "", (Pass, Fail("no prepare-graph job end on /r/.git after its start".into()))),
        ("wait set", format!("{start}{end}"), "/r/.git", "not run in time", (Pass, Fail("not within the bound: not run in time".into()))),
        ("waited on success", format!("{start}{end}"), "/r/.git", "waited 3 seconds", (Pass, Pass)),
    ] {
        let got = moved_graph_job(&log, root, wait);
        if got != want {
            failed.push(format!("{name}: got {got:?}, want {want:?}"));
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}
