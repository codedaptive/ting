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
    let single = ("/deep", "/plain", 1);
    let pending = r#""pendingChanges":{"added":0,"modified":1,"removed":0}"#;
    let clear = r#""pendingChanges":{"added":0,"modified":0,"removed":0}"#;
    let restart = "run/missed-watch/after-restart/query";
    let restart_stale = "{\"results\":[],\"completeness\":{\"complete\":false,\"reasons\":[{\"kind\":\"stale\",\"detail\":\"the index may be behind HEAD: the check of HEAD did not answer within the call's time bound\"}]},\"indexState\":[{\"folder\":\"/deep\",\"revision\":\"abc\",\"writes\":1}]}\n--- exit 0 ---\n";
    let restart_empty = "{\"results\":[],\"indexState\":[{\"folder\":\"/deep\",\"revision\":\"abc\",\"writes\":1}]}\n--- exit 0 ---\n";
    let restart_expected = "{\"results\":[{\"node\":{\"name\":\"parityLineageMissed\"},\"score\":1}]}\n--- exit 0 ---\n";
    let restart_found = "{\"results\":[{\"node\":{\"name\":\"parityLineageMissed\"},\"score\":1}],\"indexState\":[{\"folder\":\"/deep\",\"revision\":\"abc\",\"writes\":2}]}\n--- exit 0 ---\n";
    let restart_missing = "{\"results\":[],\"indexState\":[{\"folder\":\"/deep\",\"revision\":\"abc\",\"writes\":2}]}\n--- exit 0 ---\n";
    let mut failures = Vec::new();
    for (case, fresh_answer, key, watch, at_once_status, (ting_root, expected_root, levels), ting, expected, rule, line, outcome, owner) in [
        (
            "status ignores the index path",
            "",
            "run/level-1/head-fresh/status",
            "vcs",
            "",
            single,
            indexed,
            reference,
            11,
            None,
            Pass,
            sync,
        ),
        (
            "query compares the index path",
            "",
            fresh,
            "vcs",
            "",
            single,
            indexed,
            reference,
            11,
            Some(2),
            Fail("line 2: ting   \"indexPath\": \"a\" / expected   \"indexPath\": \"b\"".into()),
            sync,
        ),
        (
            "only root, state and stamp differ",
            "",
            fresh,
            "vcs",
            "",
            single,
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
            "",
            fresh,
            "vcs",
            "",
            single,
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
            "",
            fresh,
            "vcs",
            "",
            single,
            "{\"results\":[{\"score\":0.3001}],\"indexState\":[{\"folder\":\"/deep\",\"revision\":\"abc\",\"writes\":1}]}\n--- exit 0 ---\n",
            "{\"results\":[{\"score\":0.3002}]}\n--- exit 0 ---\n",
            11,
            Some(4),
            Fail("hit order matches; #1 ? ting 0.3001 expected 0.3002 rel 3.3e-4".into()),
            score,
        ),
        (
            "hits in another order",
            "",
            fresh,
            "vcs",
            "",
            single,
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
            "",
            fresh,
            "vcs",
            "",
            single,
            "same\n/deep/a.rs\nleft\nIndex: abc write 1\n--- exit 0 ---\n",
            "same\n/plain/b.rs\nright\n--- exit 0 ---\n",
            11,
            Some(2),
            Fail("line 2: ting <root>/a.rs / expected <root>/b.rs".into()),
            sync,
        ),
        ("missing deep", "", fresh, "vcs", "", single, "", ok, 11, None, Fail("no ting answer".into()), sync),
        ("missing plain", "", fresh, "vcs", "", single, ok_ting, "", 11, None, Fail("no expected answer".into()), sync),
        ("queued", "", fresh, "vcs", "", single, "--- exit 75 ---\n", ok, 11, None, Fail("ting exit 75".into()), sync),
        ("plain failed", "", fresh, "vcs", "", single, ok_ting, "--- exit 1 ---\n", 11, None, Fail("expected exit 1".into()), sync),
        (
            "two Index lines for one level",
            "",
            fresh,
            "vcs",
            "",
            single,
            "same\nIndex: abc write 1\nIndex: abc write 2\n--- exit 0 ---\n",
            "same\n--- exit 0 ---\n",
            53,
            None,
            Fail("2 Index lines, want 1".into()),
            sync,
        ),
        ("at once, edited state", "", at_once, "vcs", "", single, new_ting, new, 11, None, Pass, sync),
        ("at once, old answer lists the edit stale", "", at_once, "vcs", "", single, stale_ting, new, 11, None, Pass, late),
        ("at once, old answer not listed stale", "", at_once, "vcs", "", single, old_ting, new, 11, Some(2), Fail(old_line.into()), sync),
        ("fresh, old answer lists the edit stale", "", fresh, "vcs", "", single, stale_ting, new, 11, Some(2), Fail(stale_line.into()), sync),
        (
            "at once under the filesystem watch",
            "",
            at_once,
            "filesystem",
            "",
            single,
            old_ting,
            new,
            11,
            None,
            NotRun("at-once probe not run under the filesystem watch".into()),
            sync,
        ),
        ("at once, old answer, level status pending", "", at_once, "vcs", pending, single, old_ting, new, 11, None, Pass, late),
        ("at once, old answer, level status fresh", "", at_once, "vcs", clear, single, old_ting, new, 11, Some(2), Fail(old_line.into()), sync),
        ("at once, equal answer, level status fresh", "", at_once, "vcs", clear, single, new_ting, new, 11, None, Pass, sync),
        ("fresh, old answer, level status pending", "", fresh, "vcs", pending, single, old_ting, new, 11, Some(2), Fail(old_line.into()), sync),
        (
            "edited status with layerBuild",
            "",
            "plain/edit/edited-fresh/status",
            "vcs",
            "",
            (
                "/Users/bob/devlop/team-ting/wo/parity/parity-moved-branch-runs/p/run/levels/3-request",
                "/Users/bob/devlop/team-ting/wo/parity/parity-moved-branch-runs/p/run/expected",
                4,
            ),
            r#"{"initialized":true,"version":"1.1.4","projectPath":"/Users/bob/devlop/team-ting/wo/parity/parity-moved-branch-runs/p/run/levels/3-request","indexPath":"/Users/bob/devlop/team-ting/wo/parity/parity-moved-branch-runs/p/run/levels/3-request/.ccting","lastIndexed":"2026-12-27T10:36:16.023Z","fileCount":2857,"nodeCount":71912,"edgeCount":276326,"dbSizeBytes":339968,"walSizeBytes":247232,"backend":"PersistenceKit (SQLite) — full WAL + search sidecar","journalMode":"wal","nodesByKind":{"class":936,"constant":2484,"enum":1340,"enum_member":4258,"field":7833,"file":2844,"function":11273,"import":11727,"interface":91,"method":22414,"property":969,"struct":4038,"trait":46,"type_alias":182,"variable":1477},"languages":["c","cpp","javascript","python","ruby","rust","swift","xml","yaml"],"filesByLanguage":{"c":2,"cpp":1,"javascript":6,"python":27,"ruby":1,"rust":869,"swift":1938,"xml":1,"yaml":12},"parsedFilesByLanguage":{"c":1,"cpp":1,"javascript":6,"python":27,"ruby":1,"rust":862,"swift":1936},"unparsedLanguages":[],"pendingChanges":{"added":0,"modified":0,"removed":0},"worktreeMismatch":null,"rebuildInProgress":false,"index":{"builtWithVersion":"1.1.4","builtWithExtractionVersion":28,"currentExtractionVersion":28,"reindexRecommended":false,"frameworksChangedSinceIndex":null,"state":"complete","pendingRefs":0,"filesNeedingReindex":0,"filesWithParseErrors":0},"indexState":[{"folder":"/Users/bob/devlop/team-ting/wo/parity/parity-moved-branch-runs/p/run/levels/3-request","revision":"0f0ceb63bf3214f910b60d4ef07b86b32aaee413","writes":2,"generation":1},{"folder":"lineage-sub-zone","revision":"72476dba78a54288d1f8bfe5fd9c7954cc0c6bde","writes":1,"graph":"fa4b4610f999a52b271665b9406cd228855bba1f179d4f063a681f782b615a2b"},{"folder":"lineage-zone","revision":"b9a04698e7c3c4d51b8ee01812264d8830c9cfeb","writes":1,"graph":"02714b72097c5f21cb3aa84eae3387749bceb8227426b35b9ab815607f5fae41"},{"folder":"lineage-develop","revision":"929fb0b20d941f6b26761d4e46f985c62f1ede46","writes":1,"graph":"754f69dd85f1b6ba3026019a0b473b6892423eecbc44a1d281bf78c035c28254"}],"layerBuild":{"state":"built"}}
--- exit 0 ---
"#,
            r#"{"initialized":true,"version":"1.1.4","projectPath":"/Users/bob/devlop/team-ting/wo/parity/parity-moved-branch-runs/p/run/expected","indexPath":"/Users/bob/devlop/team-ting/wo/parity/parity-moved-branch-runs/p/run/expected/.ccting","lastIndexed":"2026-12-27T10:36:01.919Z","fileCount":2857,"nodeCount":71912,"edgeCount":276326,"dbSizeBytes":568217600,"walSizeBytes":679832,"backend":"PersistenceKit (SQLite) — full WAL + search sidecar","journalMode":"wal","nodesByKind":{"class":936,"constant":2484,"enum":1340,"enum_member":4258,"field":7833,"file":2844,"function":11273,"import":11727,"interface":91,"method":22414,"property":969,"struct":4038,"trait":46,"type_alias":182,"variable":1477},"languages":["c","cpp","javascript","python","ruby","rust","swift","xml","yaml"],"filesByLanguage":{"c":2,"cpp":1,"javascript":6,"python":27,"ruby":1,"rust":869,"swift":1938,"xml":1,"yaml":12},"parsedFilesByLanguage":{"c":1,"cpp":1,"javascript":6,"python":27,"ruby":1,"rust":862,"swift":1936},"unparsedLanguages":[],"pendingChanges":{"added":0,"modified":0,"removed":0},"worktreeMismatch":null,"rebuildInProgress":false,"index":{"builtWithVersion":"1.1.4","builtWithExtractionVersion":28,"currentExtractionVersion":28,"reindexRecommended":false,"frameworksChangedSinceIndex":null,"state":"complete","pendingRefs":0,"filesNeedingReindex":0,"filesWithParseErrors":0},"indexState":[{"folder":"/Users/bob/devlop/team-ting/wo/parity/parity-moved-branch-runs/p/run/expected","revision":"0f0ceb63bf3214f910b60d4ef07b86b32aaee413","writes":2}]}
--- exit 0 ---
"#,
            11,
            None,
            Pass,
            sync,
        ),
        (
            "level status with expected notReadInTime",
            "",
            "given/level-2/head-fresh/status",
            "vcs",
            "",
            (
                "/Users/bob/devlop/team-ting/creator/wuji-parity-1226/L2",
                "/Users/bob/devlop/team-ting/wo/parity/parity-moved-branch-runs/g/run/views/level-2",
                2,
            ),
            r#"{"initialized":true,"version":"1.1.4","projectPath":"/Users/bob/devlop/team-ting/creator/wuji-parity-1226/L2","indexPath":"/Users/bob/devlop/team-ting/creator/wuji-parity-1226/L2/.ccting","lastIndexed":"2026-12-27T10:59:42.393Z","fileCount":2855,"nodeCount":71907,"edgeCount":276320,"dbSizeBytes":339968,"walSizeBytes":0,"backend":"PersistenceKit (SQLite) — full WAL + search sidecar","journalMode":"wal","nodesByKind":{"class":936,"constant":2484,"enum":1340,"enum_member":4258,"field":7833,"file":2842,"function":11270,"import":11727,"interface":91,"method":22414,"property":969,"struct":4038,"trait":46,"type_alias":182,"variable":1477},"languages":["c","cpp","javascript","python","ruby","rust","swift","xml","yaml"],"filesByLanguage":{"c":2,"cpp":1,"javascript":6,"python":27,"ruby":1,"rust":869,"swift":1936,"xml":1,"yaml":12},"parsedFilesByLanguage":{"c":1,"cpp":1,"javascript":6,"python":27,"ruby":1,"rust":862,"swift":1934},"unparsedLanguages":[],"pendingChanges":{"added":0,"modified":0,"removed":0},"worktreeMismatch":null,"rebuildInProgress":false,"index":{"builtWithVersion":"1.1.4","builtWithExtractionVersion":28,"currentExtractionVersion":28,"reindexRecommended":true,"frameworksChangedSinceIndex":{"added":[],"removed":["swiftui","uikit"]},"state":"complete","pendingRefs":0,"filesNeedingReindex":0,"filesWithParseErrors":0},"indexState":[{"folder":"/Users/bob/devlop/team-ting/creator/wuji-parity-1226/L2","revision":"36f4cbe11c2b68ba5ca782886419735fc2034ede","writes":1,"generation":1},{"folder":"zone/z","revision":"4cb153095ab441c825093cc7a0e286a9d685e49a","writes":1,"graph":"e506110dd3903eb72740343b8f6d219addd19c60d902604f0075d116f3f39503"}],"layerBuild":{"state":"built"}}
--- exit 0 ---
"#,
            r#"{"initialized":true,"version":"1.1.4","projectPath":"/Users/bob/devlop/team-ting/wo/parity/parity-moved-branch-runs/g/run/views/level-2","indexPath":"/Users/bob/devlop/team-ting/wo/parity/parity-moved-branch-runs/g/run/views/level-2/.ccting","lastIndexed":"2026-12-27T11:06:31.540Z","fileCount":2855,"nodeCount":71907,"edgeCount":276320,"dbSizeBytes":568344576,"walSizeBytes":0,"backend":"PersistenceKit (SQLite) — full WAL + search sidecar","journalMode":"wal","nodesByKind":{"class":936,"constant":2484,"enum":1340,"enum_member":4258,"field":7833,"file":2842,"function":11270,"import":11727,"interface":91,"method":22414,"property":969,"struct":4038,"trait":46,"type_alias":182,"variable":1477},"languages":["c","cpp","javascript","python","ruby","rust","swift","xml","yaml"],"filesByLanguage":{"c":2,"cpp":1,"javascript":6,"python":27,"ruby":1,"rust":869,"swift":1936,"xml":1,"yaml":12},"parsedFilesByLanguage":{"c":1,"cpp":1,"javascript":6,"python":27,"ruby":1,"rust":862,"swift":1934},"unparsedLanguages":[],"pendingChanges":{"added":0,"modified":0,"removed":0},"worktreeMismatch":null,"rebuildInProgress":false,"index":{"builtWithVersion":"1.1.4","builtWithExtractionVersion":28,"currentExtractionVersion":28,"state":"complete","pendingRefs":0},"notReadInTime":["reindexRecommended","frameworksChangedSinceIndex","filesNeedingReindex","filesWithParseErrors"],"indexState":[{"folder":"/Users/bob/devlop/team-ting/wo/parity/parity-moved-branch-runs/g/run/views/level-2","revision":"36f4cbe11c2b68ba5ca782886419735fc2034ede","writes":1}]}
--- exit 0 ---
"#,
            11,
            None,
            Pass,
            "not judged: filesNeedingReindex, filesWithParseErrors, frameworksChangedSinceIndex, reindexRecommended; sync crates/index/src/overlay/sync_overlay.rs:87",
        ),
        (
            "late reference status, null index fields not judged",
            "",
            "moot-plain-4/level-3/head-fresh/status",
            "vcs",
            "",
            (
                "/Users/bob/devlop/team-ting/wo/parity/parity-lineage-fresh-2cfc/p/run/levels/2-sub-zone",
                "/Users/bob/devlop/team-ting/wo/parity/parity-lineage-fresh-2cfc/p/run/views/level-3",
                3,
            ),
            r#"{"initialized":true,"version":"1.1.4","projectPath":"/Users/bob/devlop/team-ting/wo/parity/parity-lineage-fresh-2cfc/p/run/levels/2-sub-zone","indexPath":"/Users/bob/devlop/team-ting/wo/parity/parity-lineage-fresh-2cfc/p/run/levels/2-sub-zone/.ccting","fileCount":2857,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"builtWithVersion":"1.1.4","builtWithExtractionVersion":28,"currentExtractionVersion":28,"reindexRecommended":true,"state":"complete","pendingRefs":0},"indexState":[{"folder":"/Users/bob/devlop/team-ting/wo/parity/parity-lineage-fresh-2cfc/p/run/levels/2-sub-zone","revision":"f321dd4ff182087014d4baa1c8acfafbe55cccbb","writes":2,"generation":1},{"folder":"lineage-zone","revision":"5cae2d7b75363fb4422a976c20a37ba0ce7286c6","writes":1,"graph":"fdc1014e1751b51c709f5a3cb331bd1141babc2160a5f79c144d6b6a6df656f2"},{"folder":"lineage-develop","revision":"9bb65aa0d931ee5e76dd4a169cdd1fbc41521412","writes":1,"graph":"ed8165dfc9aa49ab4a4e86018135a8705bc3c4696a186a68a935271e184db8e6"}],"layerBuild":{"state":"built"}}
--- exit 0 ---
"#,
            r#"{"notReadInTime":["fileCount","pendingRefs","reindexRecommended","pendingChanges"],"initialized":true,"version":"1.1.4","projectPath":"/Users/bob/devlop/team-ting/wo/parity/parity-lineage-fresh-2cfc/p/run/views/level-3","indexPath":"/Users/bob/devlop/team-ting/wo/parity/parity-lineage-fresh-2cfc/p/run/views/level-3/.ccting","index":{"builtWithVersion":null,"builtWithExtractionVersion":null,"currentExtractionVersion":28,"state":null}}
--- exit 0 ---
"#,
            11,
            None,
            Pass,
            "not judged: fileCount, index.builtWithExtractionVersion, index.builtWithVersion, index.state, pendingChanges, pendingRefs, reindexRecommended; sync crates/index/src/overlay/sync_overlay.rs:87",
        ),
        (
            "part named by ting's notReadInTime not judged",
            "",
            "run/level-1/head-fresh/status",
            "vcs",
            "",
            single,
            "{\"notReadInTime\":[\"fileCount\"],\"initialized\":true,\"indexState\":[{\"folder\":\"/deep\",\"revision\":\"abc\",\"writes\":1}]}\n--- exit 0 ---\n",
            "{\"initialized\":true,\"fileCount\":42}\n--- exit 0 ---\n",
            11,
            None,
            Pass,
            "not judged: fileCount; sync crates/index/src/overlay/sync_overlay.rs:87",
        ),
        (
            "mirror: ting null is judged",
            "",
            "run/level-1/head-fresh/status",
            "vcs",
            "",
            single,
            "{\"notReadInTime\":[\"fileCount\"],\"index\":{\"builtWithVersion\":null},\"indexState\":[{\"folder\":\"/deep\",\"revision\":\"abc\",\"writes\":1}]}\n--- exit 0 ---\n",
            "{\"index\":{\"builtWithVersion\":\"1.1.4\"}}\n--- exit 0 ---\n",
            11,
            Some(3),
            Fail("line 3: ting     \"builtWithVersion\": null / expected     \"builtWithVersion\": \"1.1.4\"".into()),
            "not judged: fileCount; sync crates/index/src/overlay/sync_overlay.rs:87",
        ),
        (
            "Rust null judged when the reference carries notReadInTime",
            "",
            "run/level-1/head-fresh/status",
            "vcs",
            "",
            single,
            "{\"index\":{\"builtWithVersion\":null},\"indexState\":[{\"folder\":\"/deep\",\"revision\":\"abc\",\"writes\":1}]}\n--- exit 0 ---\n",
            "{\"notReadInTime\":[\"fileCount\"],\"index\":{\"builtWithVersion\":\"1.1.4\"}}\n--- exit 0 ---\n",
            11,
            Some(3),
            Fail("line 3: ting     \"builtWithVersion\": null / expected     \"builtWithVersion\": \"1.1.4\"".into()),
            "not judged: fileCount; sync crates/index/src/overlay/sync_overlay.rs:87",
        ),
        (
            "at once, late status names the parts not judged",
            "",
            "run/edit/edited/status",
            "vcs",
            pending,
            single,
            "{\"initialized\":false,\"notReadInTime\":[\"fileCount\"],\"indexState\":[{\"folder\":\"/deep\",\"revision\":\"abc\",\"writes\":1}]}\n--- exit 0 ---\n",
            "{\"initialized\":true,\"fileCount\":42}\n--- exit 0 ---\n",
            11,
            None,
            Pass,
            "not judged: fileCount; not reconciled in time: sync crates/index/src/overlay/sync_overlay.rs:87",
        ),
        (
            "reference null judged when the reference carries no notReadInTime",
            "",
            "run/level-1/head-fresh/status",
            "vcs",
            "",
            single,
            "{\"index\":{\"builtWithVersion\":\"1.1.4\"},\"indexState\":[{\"folder\":\"/deep\",\"revision\":\"abc\",\"writes\":1}]}\n--- exit 0 ---\n",
            "{\"index\":{\"builtWithVersion\":null}}\n--- exit 0 ---\n",
            11,
            Some(3),
            Fail("line 3: ting     \"builtWithVersion\": \"1.1.4\" / expected     \"builtWithVersion\": null".into()),
            sync,
        ),
        (
            "reference null inside an array element not judged",
            "",
            "run/level-1/head-fresh/status",
            "vcs",
            "",
            single,
            "{\"languages\":[{\"name\":\"rust\",\"files\":869}],\"indexState\":[{\"folder\":\"/deep\",\"revision\":\"abc\",\"writes\":1}]}\n--- exit 0 ---\n",
            "{\"notReadInTime\":[\"fileCount\"],\"languages\":[{\"name\":\"rust\",\"files\":null}]}\n--- exit 0 ---\n",
            11,
            None,
            Pass,
            "not judged: fileCount, languages.0.files; sync crates/index/src/overlay/sync_overlay.rs:87",
        ),
        (
            "layered status leaves lineage out",
            "",
            "run/level-3/head-fresh/status",
            "vcs",
            "",
            ("/deep", "/plain", 3),
            "{\"initialized\":true,\"lineage\":[{\"branch\":\"zone/z\"}],\"indexState\":[{\"folder\":\"/deep\",\"revision\":\"abc\",\"writes\":1,\"generation\":1},{\"folder\":\"req/z/r2\",\"revision\":\"abc\",\"writes\":1,\"graph\":\"g2\"},{\"folder\":\"zone/z\",\"revision\":\"abc\",\"writes\":1,\"graph\":\"gz\"}]}\n--- exit 0 ---\n",
            "{\"initialized\":true,\"lineage\":null,\"indexState\":[{\"folder\":\"/deep\",\"revision\":\"abc\",\"writes\":1,\"generation\":1},{\"folder\":\"req/z/r2\",\"revision\":\"abc\",\"writes\":1,\"graph\":\"g2\"},{\"folder\":\"zone/z\",\"revision\":\"abc\",\"writes\":1,\"graph\":\"gz\"}]}\n--- exit 0 ---\n",
            11,
            None,
            Pass,
            sync,
        ),
        (
            "flat status compares lineage",
            "",
            "run/level-1/head-fresh/status",
            "vcs",
            "",
            single,
            "{\"initialized\":true,\"lineage\":[{\"branch\":\"zone/z\"}],\"indexState\":[{\"folder\":\"/deep\",\"revision\":\"abc\",\"writes\":1}]}\n--- exit 0 ---\n",
            "{\"initialized\":true,\"lineage\":null,\"indexState\":[{\"folder\":\"/deep\",\"revision\":\"abc\",\"writes\":1}]}\n--- exit 0 ---\n",
            11,
            Some(3),
            Fail("line 3: ting   \"lineage\": [ / expected   \"lineage\": null".into()),
            sync,
        ),
        (
            "late indexState is not run",
            "",
            "run/level-3/head-fresh/status",
            "vcs",
            "",
            ("/deep", "/plain", 3),
            "{\"notReadInTime\":[\"indexState\"],\"initialized\":true}\n--- exit 0 ---\n",
            "{\"initialized\":true}\n--- exit 0 ---\n",
            53,
            None,
            NotRun("indexState not read in time".into()),
            sync,
        ),
        (
            "missing indexState without a late mark still fails",
            "",
            "run/level-3/head-fresh/status",
            "vcs",
            "",
            ("/deep", "/plain", 3),
            "{\"initialized\":true}\n--- exit 0 ---\n",
            "{\"initialized\":true}\n--- exit 0 ---\n",
            53,
            None,
            Fail("indexState has 0 layers, want 3".into()),
            sync,
        ),
        (
            "after restart, marked stale, fresh finds the symbol",
            restart_found,
            restart,
            "vcs",
            "",
            single,
            restart_stale,
            restart_expected,
            11,
            None,
            Pass,
            "head not checked in time: sync crates/index/src/overlay/sync_overlay.rs:87",
        ),
        (
            "after restart, marked stale, fresh lacks the symbol",
            restart_missing,
            restart,
            "vcs",
            "",
            single,
            restart_stale,
            restart_expected,
            11,
            None,
            Fail("stale first answer; the -fresh answer lacks parityLineageMissed".into()),
            sync,
        ),
        (
            "after restart, unmarked empty answer fails",
            restart_found,
            restart,
            "vcs",
            "",
            single,
            restart_empty,
            restart_expected,
            11,
            Some(2),
            Fail("line 2: ting   \"results\": [] / expected   \"results\": [".into()),
            sync,
        ),
    ] {
        let facts = StepFacts {
            ting_root,
            expected_root,
            watch,
            levels,
            at_once_status,
            edited_file: "parity-lineage/Level0.swift",
            fresh_answer,
        };
        let got = judge_step(key, ting, expected, &facts);
        if got.rule != rule || got.owner != owner || got.answer != key || got.line != line || got.outcome != outcome {
            failures.push(format!(
                "{case}: expected ({rule:?}, {owner:?}, {key:?}, {line:?}, {outcome:?}), got ({:?}, {:?}, {:?}, {:?}, {:?})",
                got.rule, got.owner, got.answer, got.line, got.outcome,
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
