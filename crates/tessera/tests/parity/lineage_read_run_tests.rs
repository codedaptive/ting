// codechi:test zit
use crate::done::lineage::read_lineage_run;
use crate::test_dir::TestDir;

#[test]
fn zut_read_lineage_run() {
    let root = TestDir::new("lineage");
    let dir = root.path.join("moot-plain-3");
    for (path, value) in [
        ("edit/undo/query.ting.txt", "reverted"),
        ("edit/change/query.expected.txt", "plain"),
        ("edit/change/query.ting.txt", "deep"),
        ("edit/change/callers.expected.txt", "call site"),
        ("guidance/status.txt", "status answer"),
        ("guidance/explore.txt", "explore answer"),
        ("ninth/builder.log", "job line"),
        ("ninth/before.tsv", "state/a\t1\tx\n"),
        ("parent-moves/builder.log", "prepare line"),
        ("parent-moves/answer.txt", "{\"results\": []}"),
        ("depth/level-1.json", "{\"indexState\": []}"),
        ("level-2/head-fresh/query.ting.txt", "level two"),
        ("level-2/head-fresh/query.expected.txt", "view two"),
        ("level-3/head-fresh/query.ting.txt", "level three"),
        ("storage/01-first-checkout/files.tsv", "clone\ta\t1\n"),
    ] {
        root.write(&format!("moot-plain-3/{path}"), value);
    }
    let error = read_lineage_run(&dir).unwrap_err();
    assert!(error.contains("moot-plain-3/facts.tsv"), "{error}");
    root.write("moot-plain-3/facts.tsv", "levels\t3\nbroke\tfirst\nbroke\tsecond\n");
    let run = read_lineage_run(&dir).unwrap();
    assert_eq!(run.name, "moot-plain-3");
    assert_eq!(run.facts, [
        ("levels".into(), "3".into()),
        ("broke".into(), "first".into()),
        ("broke".into(), "second".into()),
    ]);
    assert_eq!(run.steps, [
        ("moot-plain-3/edit/change/callers".into(), "".into(), "call site".into()),
        ("moot-plain-3/edit/change/query".into(), "deep".into(), "plain".into()),
        ("moot-plain-3/edit/undo/query".into(), "reverted".into(), "".into()),
        ("moot-plain-3/level-2/head-fresh/query".into(), "level two".into(), "view two".into()),
        ("moot-plain-3/level-3/head-fresh/query".into(), "level three".into(), "".into()),
    ]);
    assert_eq!(run.guidance, [
        ("explore".into(), "explore answer".into()),
        ("status".into(), "status answer".into()),
    ]);
    assert_eq!(run.ninth, [
        ("before.tsv".into(), "state/a\t1\tx\n".into()),
        ("builder.log".into(), "job line".into()),
    ]);
    assert_eq!(run.parent_moves, [
        ("answer.txt".into(), "{\"results\": []}".into()),
        ("builder.log".into(), "prepare line".into()),
    ]);
    assert!(run.steps.iter().all(|(id, _, _)| !id.contains("parent-moves")), "{:?}", run.steps);
}
