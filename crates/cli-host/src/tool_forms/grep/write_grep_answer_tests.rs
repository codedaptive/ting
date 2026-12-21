// codechi:test rit
use super::write_grep_answer::write_grep_answer;
use ::store::{IndexCompletion, LayerId, LayerState, StateRead};
use tool_grep::grep::result::{GrepGroup, GrepHit, GrepResult};
use tool_support::folder::PARTIAL_INDEX_SIGN;
use tool_support::text_search::{GrepError, GrepTruncated};

fn state() -> Vec<LayerState> {
    states(IndexCompletion::Complete)
}

fn states(completion: IndexCompletion) -> Vec<LayerState> {
    vec![LayerState { layer: LayerId::new("/repo/.ccting/ccting.db"), recorded_revision: Some("rev".into()), writes: 2, completion }]
}

fn write(read: StateRead<Result<GrepResult, GrepError>>, stale: &[String], json: bool, partial: bool) -> (i32, String, String) {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = write_grep_answer(read, stale, "needle", json, partial, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

fn empty() -> GrepResult {
    GrepResult {
        pattern: "needle".into(),
        files_searched: 1,
        total_hits: 0,
        groups: vec![],
        truncated: GrepTruncated { files: 0, hits: 0 },
        saved: None,
        strict: false,
    }
}

fn one_hit() -> GrepResult {
    let mut result = empty();
    result.total_hits = 1;
    result.groups.push(GrepGroup {
        symbol: None,
        path: "src/a.ts".into(),
        in_degree: 0,
        hits: vec![GrepHit { line: 3, text: "needle".into(), cut_surrogate: None }],
        questionable_in_degree: None,
        stale: false,
    });
    result
}

const HITS: &str = "\"needle\" — 1 hits in 1 symbols across 1 files (searched 1 indexed files)\n\nsrc/a.ts (module level) · 0 in-edges\n  L3: needle\n";
const NOTE: &str = "no hits for \"needle\" in 1 indexed files. The pattern may be too specific — retry with a bare symbol name or short substring (drop the receiver, full signature, and regex anchors). All indexed code was searched; use a raw grep only for unindexed files (docs, configs, brand-new files)";
const RESULT: &str = "{\n  \"pattern\": \"needle\",\n  \"filesSearched\": 1,\n  \"totalHits\": 0,\n  \"groups\": [],\n  \"truncated\": {\n    \"files\": 0,\n    \"hits\": 0\n  },\n  \"allHits\": 0";
const INDEX: &str = "  \"indexState\": [\n    {\n      \"folder\": \"/repo\",\n      \"revision\": \"rev\",\n      \"writes\": 2\n    }\n  ]";
const MISSING: &str = "May be missing edges: the index's last build or sync did not finish";
const UNFINISHED: &str = "  \"completeness\": {\n    \"complete\": false,\n    \"reasons\": [\n      {\n        \"kind\": \"incomplete-index\",\n        \"detail\": \"the index's last build or sync did not finish\"\n      }\n    ]\n  }";
const STALE: &str = "  \"staleFiles\": [\n    \"src/a.ts\"\n  ]";

#[test]
fn zut_write_grep_answer() {
    let sign = PARTIAL_INDEX_SIGN;
    let json = format!("{RESULT},\n{INDEX}");
    let unfinished = || states(IndexCompletion::Incomplete);
    let mut cut = one_hit();
    cut.truncated.hits = 1;
    let cut_text = "\"needle\" — 1 hits in 1 symbols across 1 files (searched 1 indexed files)\n(truncated: 1 more hit beyond the cap — narrow with --in or refine the pattern)\nShowing 1 of 2 hits; pass --limit 2 to show all.\n\nsrc/a.ts (module level) · 0 in-edges\n  L3: needle\n";
    let cut_json = r#"{
  "pattern": "needle",
  "filesSearched": 1,
  "totalHits": 1,
  "groups": [
    {
      "symbol": null,
      "path": "src/a.ts",
      "inDegree": 0,
      "hits": [
        {
          "line": 3,
          "text": "needle"
        }
      ]
    }
  ],
  "truncated": {
    "files": 0,
    "hits": 1
  },
  "allHits": 2"#;
    let rows = [
        ("cut hits", StateRead::Read { value: Ok(cut.clone()), states: state() }, vec![], false, false, (0, format!("{cut_text}\nIndex: rev write 2\n"), "".into())),
        ("cut json", StateRead::Read { value: Ok(cut), states: state() }, vec![], true, false, (0, format!("{cut_json},\n{INDEX}\n}}\n"), "".into())),
        ("hits", StateRead::Read { value: Ok(one_hit()), states: state() }, vec![], false, false, (0, format!("{HITS}\nIndex: rev write 2\n"), "".into())),
        ("stale hits", StateRead::Read { value: Ok(one_hit()), states: state() }, vec!["src/a.ts".into()], false, false, (0, format!("{HITS}\nStale: src/a.ts\nIndex: rev write 2\n"), "".into())),
        ("zero hits", StateRead::Read { value: Ok(empty()), states: state() }, vec![], false, false, (0, "".into(), format!("{NOTE}\n\nIndex: rev write 2\n"))),
        ("json", StateRead::Read { value: Ok(empty()), states: state() }, vec![], true, false, (0, format!("{json}\n}}\n"), "".into())),
        ("json stale", StateRead::Read { value: Ok(empty()), states: state() }, vec!["src/a.ts".into()], true, false, (0, format!("{json},\n{STALE}\n}}\n"), "".into())),
        ("unfinished hits", StateRead::Read { value: Ok(one_hit()), states: unfinished() }, vec![], false, false, (0, format!("{HITS}\n{MISSING}\nIndex: rev write 2\n"), "".into())),
        ("unfinished stale hits", StateRead::Read { value: Ok(one_hit()), states: unfinished() }, vec!["src/a.ts".into()], false, false, (0, format!("{HITS}\n{MISSING}\nStale: src/a.ts\nIndex: rev write 2\n"), "".into())),
        ("unfinished zero hits", StateRead::Read { value: Ok(empty()), states: unfinished() }, vec![], false, false, (0, "".into(), format!("{NOTE}\n\n{MISSING}\nIndex: rev write 2\n"))),
        ("unfinished json", StateRead::Read { value: Ok(empty()), states: unfinished() }, vec![], true, false, (0, format!("{RESULT},\n{UNFINISHED},\n{INDEX}\n}}\n"), "".into())),
        ("unfinished json stale", StateRead::Read { value: Ok(empty()), states: unfinished() }, vec!["src/a.ts".into()], true, false, (0, format!("{RESULT},\n{UNFINISHED},\n{INDEX},\n{STALE}\n}}\n"), "".into())),
        ("partial hits", StateRead::Read { value: Ok(one_hit()), states: state() }, vec![], false, true, (0, format!("{HITS}\nIndex: rev write 2\n\n{sign}\n"), "".into())),
        ("partial zero hits", StateRead::Read { value: Ok(empty()), states: state() }, vec![], false, true, (0, "".into(), format!("{NOTE}\n\nIndex: rev write 2\n\n{sign}\n"))),
        ("partial json", StateRead::Read { value: Ok(empty()), states: state() }, vec![], true, true, (0, format!("{json}\n}}\n"), format!("{sign}\n"))),
        ("pattern error", StateRead::Read { value: Err(GrepError::Pattern("bad syntax".into())), states: state() }, vec![], false, false, (1, "".into(), "✗ invalid pattern \"needle\": bad syntax\n".into())),
        ("scope error partial", StateRead::Read { value: Err(GrepError::Scope("bad scope".into())), states: state() }, vec!["src/a.ts".into()], false, true, (1, "".into(), "✗ bad scope\n".into())),
        ("search error", StateRead::Read { value: Err(GrepError::Failed("oops".into())), states: state() }, vec![], false, false, (1, "".into(), "✗ grep failed: oops\n".into())),
        ("unsettled text", StateRead::Unsettled { states: state() }, vec![], false, false, (0, "May be missing edges: cut short by the index changing during all 3 reads\nIndex: rev write 2\n".into(), "".into())),
        ("unsettled unfinished text", StateRead::Unsettled { states: unfinished() }, vec![], false, false, (0, "May be missing edges: cut short by the index changing during all 3 reads; the index's last build or sync did not finish\nIndex: rev write 2\n".into(), "".into())),
        ("unsettled json", StateRead::Unsettled { states: state() }, vec![], true, false, (0, "{\n  \"completeness\": {\n    \"complete\": false,\n    \"reasons\": [\n      {\n        \"kind\": \"cut-short\",\n        \"detail\": \"cut short by the index changing during all 3 reads\"\n      }\n    ]\n  },\n  \"indexState\": [\n    {\n      \"folder\": \"/repo\",\n      \"revision\": \"rev\",\n      \"writes\": 2\n    }\n  ]\n}\n".into(), "".into())),
    ];
    for (name, read, stale, json, partial, expected) in rows {
        assert_eq!(write(read, &stale, json, partial), expected, "{name}");
    }
}
