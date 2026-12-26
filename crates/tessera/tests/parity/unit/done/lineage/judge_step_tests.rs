// codechi:test zut
use crate::done::lineage::{judge_step, StepFacts};
use crate::done::RuleOutcome::{Fail, NotRun, Pass};

#[test]
fn zut_judge_step() {
    let ok = "--- exit 0 ---\n";
    let ok_ting = "Index: abc write 1\n--- exit 0 ---\n";
    let sync = "sync crates/index/src/overlay/sync_overlay.rs:87";
    let search = "tools crates/search/src/search/rank/keep_best_hits.rs:4";
    let score = "tools crates/search/src/search/rank/search_nodes_on_catalog.rs:68 and :75";
    let late = "not reconciled in time: sync crates/index/src/overlay/sync_overlay.rs:87";
    let fresh = "run/edit/edited-fresh/query";
    let at_once = "run/edit/edited/query";
    let new = "{\"path\":\"/plain/new.rs\"}\n--- exit 0 ---\n";
    let new_ting = "{\"path\":\"/deep/new.rs\",\"indexState\":[{\"folder\":\"/deep\",\"revision\":\"abc\",\"writes\":1}]}\n--- exit 0 ---\n";
    let old_ting = "{\"path\":\"/deep/old.rs\",\"indexState\":[{\"folder\":\"/deep\",\"revision\":\"abc\",\"writes\":1}]}\n--- exit 0 ---\n";
    let stale_ting = "{\"path\":\"/deep/old.rs\",\"staleFiles\":[\"parity-lineage/Level0.swift\"],\
        \"completeness\":{\"complete\":false,\"reasons\":[{\"kind\":\"stale\",\"detail\":\"not reconciled in time\"}]},\
        \"indexState\":[{\"folder\":\"/deep\",\"revision\":\"abc\",\"writes\":1}]}\n--- exit 0 ---\n";
    let old_line = "line 2: ting   \"path\": \"<root>/old.rs\" / expected   \"path\": \"<root>/new.rs\"";
    let stale_line = "line 2: ting   \"path\": \"<root>/old.rs\", / expected   \"path\": \"<root>/new.rs\"";
    let indexed = "{\"indexPath\":\"a\",\"indexState\":[{\"folder\":\"/deep\",\
        \"revision\":\"abc\",\"writes\":1}]}\n--- exit 0 ---\n";
    let reference = "{\"indexPath\":\"b\"}\n--- exit 0 ---\n";
    for (case, key, watch, ting, expected, rule, line, outcome, owner) in [
        (
            "status ignores the index path",
            "run/level-1/head-fresh/status",
            "vcs",
            indexed,
            reference,
            11,
            None,
            Pass,
            sync,
        ),
        (
            "query compares the index path",
            fresh,
            "vcs",
            indexed,
            reference,
            11,
            Some(2),
            Fail("line 2: ting   \"indexPath\": \"a\" / expected   \"indexPath\": \"b\"".into()),
            sync,
        ),
        (
            "only root, state and stamp differ",
            fresh,
            "vcs",
            "{\"path\":\"/deep/a.rs\",\"indexState\":[{\"folder\":\"/deep\",\"revision\":\"abc\",\"writes\":1}],\
                \"updatedAt\":1796678308895}\n--- exit 0 ---\n",
            "{\"path\":\"/plain/a.rs\",\"indexState\":[{\"folder\":\"/plain\",\"revision\":\"abc\",\"writes\":3}],\
                \"updatedAt\":1796678309901}\n--- exit 0 ---\n",
            11,
            None,
            Pass,
            sync,
        ),
        (
            "only saved output size differs",
            fresh,
            "vcs",
            "{\"saved\":{\"output_chars\":900},\"results\":[{\"name\":\"a\",\"score\":0.3001}],\
                \"indexState\":[{\"folder\":\"/deep\",\"revision\":\"abc\",\"writes\":1}]}\n--- exit 0 ---\n",
            "{\"saved\":{\"output_chars\":700},\"results\":[{\"name\":\"a\",\"score\":0.3001}]}\n--- exit 0 ---\n",
            11,
            None,
            Pass,
            sync,
        ),
        (
            "nested score differs",
            fresh,
            "vcs",
            "{\"results\":[{\"score\":0.3001}],\"indexState\":[{\"folder\":\"/deep\",\"revision\":\"abc\",\"writes\":1}]}\n--- exit 0 ---\n",
            "{\"results\":[{\"score\":0.3002}]}\n--- exit 0 ---\n",
            11,
            Some(4),
            Fail("hit order matches; #1 ? ting 0.3001 expected 0.3002 rel 3.3e-4".into()),
            score,
        ),
        (
            "hits in another order",
            fresh,
            "vcs",
            "{\"results\":[{\"node\":{\"name\":\"A\"},\"score\":5},{\"node\":{\"name\":\"B\"},\"score\":4}],\
                \"indexState\":[{\"folder\":\"/deep\",\"revision\":\"abc\",\"writes\":1}]}\n--- exit 0 ---\n",
            "{\"results\":[{\"node\":{\"name\":\"B\"},\"score\":4},{\"node\":{\"name\":\"A\"},\"score\":5}]}\n--- exit 0 ---\n",
            11,
            Some(5),
            Fail("hit order differs: ting A, B / expected B, A".into()),
            search,
        ),
        (
            "first different line",
            fresh,
            "vcs",
            "same\n/deep/a.rs\nleft\nIndex: abc write 1\n--- exit 0 ---\n",
            "same\n/plain/b.rs\nright\n--- exit 0 ---\n",
            11,
            Some(2),
            Fail("line 2: ting <root>/a.rs / expected <root>/b.rs".into()),
            sync,
        ),
        ("missing deep", fresh, "vcs", "", ok, 11, None, Fail("no ting answer".into()), sync),
        ("missing plain", fresh, "vcs", ok_ting, "", 11, None, Fail("no expected answer".into()), sync),
        ("queued", fresh, "vcs", "--- exit 75 ---\n", ok, 11, None, Fail("ting exit 75".into()), sync),
        ("plain failed", fresh, "vcs", ok_ting, "--- exit 1 ---\n", 11, None, Fail("expected exit 1".into()), sync),
        (
            "two Index lines for one level",
            fresh,
            "vcs",
            "same\nIndex: abc write 1\nIndex: abc write 2\n--- exit 0 ---\n",
            "same\n--- exit 0 ---\n",
            53,
            None,
            Fail("2 Index lines, want 1".into()),
            sync,
        ),
        ("at once, edited state", at_once, "vcs", new_ting, new, 11, None, Pass, sync),
        ("at once, old answer lists the edit stale", at_once, "vcs", stale_ting, new, 11, None, Pass, late),
        ("at once, old answer not listed stale", at_once, "vcs", old_ting, new, 11, Some(2), Fail(old_line.into()), sync),
        ("fresh, old answer lists the edit stale", fresh, "vcs", stale_ting, new, 11, Some(2), Fail(stale_line.into()), sync),
        (
            "at once under the filesystem watch",
            at_once,
            "filesystem",
            old_ting,
            new,
            11,
            None,
            NotRun("at-once probe not run under the filesystem watch".into()),
            sync,
        ),
    ] {
        let facts = StepFacts {
            ting_root: "/deep",
            expected_root: "/plain",
            watch,
            levels: 1,
            edited_file: "parity-lineage/Level0.swift",
        };
        let got = judge_step(key, ting, expected, &facts);
        assert_eq!(got.rule, rule, "{case}");
        assert_eq!(got.owner, owner, "{case}");
        assert_eq!(got.answer, key, "{case}");
        assert_eq!((got.line, got.outcome), (line, outcome), "{case}");
    }
}
