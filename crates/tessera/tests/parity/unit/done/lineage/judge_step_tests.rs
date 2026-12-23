// codechi:test zut
use crate::done::lineage::judge_step;
use crate::done::RuleOutcome::{Fail, Pass};

#[test]
fn zut_judge_step() {
    let ok = "--- exit 0 ---\n";
    let sync = "sync crates/index/src/overlay/sync_overlay.rs:87";
    let search = "tools crates/search/src/search/rank/search_nodes_on_catalog.rs:75";
    for (case, ting, expected, line, outcome, owner) in [
        (
            "only root, state and stamp differ",
            "{\"path\":\"/deep/a.rs\",\"indexState\":[1,2],\"updatedAt\":1796678308895}\n--- exit 0 ---\n",
            "{\"path\":\"/plain/a.rs\",\"indexState\":[3],\"updatedAt\":1796678309901}\n--- exit 0 ---\n",
            None,
            Pass,
            sync,
        ),
        (
            "only saved output size differs",
            "{\"saved\":{\"output_chars\":900},\"results\":[{\"name\":\"a\",\"score\":0.3001}]}\n--- exit 0 ---\n",
            "{\"saved\":{\"output_chars\":700},\"results\":[{\"name\":\"a\",\"score\":0.3001}]}\n--- exit 0 ---\n",
            None,
            Pass,
            sync,
        ),
        (
            "nested score differs",
            "{\"results\":[{\"score\":0.3001}]}\n--- exit 0 ---\n",
            "{\"results\":[{\"score\":0.3002}]}\n--- exit 0 ---\n",
            Some(4),
            Fail("hit order matches; #1 ? ting 0.3001 expected 0.3002 rel 3.3e-4".into()),
            search,
        ),
        (
            "tied hits reordered",
            "{\"results\":[{\"id\":1,\"score\":5},{\"id\":2,\"score\":5}]}\n--- exit 0 ---\n",
            "{\"results\":[{\"id\":2,\"score\":5},{\"id\":1,\"score\":5}]}\n--- exit 0 ---\n",
            None,
            Pass,
            search,
        ),
        (
            "first different line",
            "same\n/deep/a.rs\nleft\n--- exit 0 ---\n",
            "same\n/plain/b.rs\nright\n--- exit 0 ---\n",
            Some(2),
            Fail("line 2: ting <root>/a.rs / expected <root>/b.rs".into()),
            sync,
        ),
        ("missing deep", "", ok, None, Fail("no ting answer".into()), sync),
        ("missing plain", ok, "", None, Fail("no expected answer".into()), sync),
        ("queued", "--- exit 75 ---\n", ok, None, Fail("ting exit 75".into()), sync),
        ("plain failed", ok, "--- exit 1 ---\n", None, Fail("expected exit 1".into()), sync),
    ] {
        let got = judge_step("run/edit/add/query", ting, expected, "/deep", "/plain");
        assert_eq!(got.rule, 11, "{case}");
        assert_eq!(got.owner, owner, "{case}");
        assert_eq!(got.answer, "run/edit/add/query", "{case}");
        assert_eq!((got.line, got.outcome), (line, outcome), "{case}");
    }
}
