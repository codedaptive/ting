//! Real calls check eight retained calls, counters that outlive the call window, a four-call read view and four projects.
//! Response lengths use UTF-16 units; source totals sum the file counters. For each file recorded by a trimmed skeleton
//! answer, every recorded line, including blanks, must match its own fenced section byte for byte. A later call must show
//! and record the beta return line that the first answer elided; this does not force the final hard-ceiling drop path.
//! These fixtures do not exercise the 24-file or 24-range caps. Their synthetic coverage is
//! `caps_drop_detail_never_add_unemitted_ranges` in `crates/tool-explore/src/explore/session/explore_session_state_tests.rs`.
use std::ffi::OsStr;

use serde_json::{json, Value};
use ::shared::test_support::TempDir;
use ::tool_explore::explore::dedup::{file_fingerprint, with_explore_dedup};

use super::indexed_repo::IndexedRepo;
use super::tool_explore_session_fixture::{ask, engine, explore, index_at, probe, session, snapshot, ALPHA};
use super::tool_explore_session_read::{
    assert_delivered_exactly, covers_line, pointed_at, project_of, recorded_file, utf16,
};
use super::tool_explore_skeleton::{skeleton_repo, SKELETON_QUERY};

const BASE: &str = "export interface Step {\n  run(input: string): string;\n}\n";
const PIPELINE: &str = "import { Step } from './base';\n\nexport function runPipeline(step: Step, input: string): string {\n    return runStage(step, input);\n}\n\nexport function runStage(step: Step, input: string): string {\n    return finishStage(step.run(input));\n}\n\nexport function finishStage(output: string): string {\n    return output;\n}\n";
const ALPHA_STEP: &str = "import { Step } from './base';\n\nexport class AlphaStep implements Step {\n    run(input: string): string {\n        return input + 'a';\n    }\n}\n";
const GAMMA_STEP: &str = "import { Step } from './base';\n\nexport class GammaStep implements Step {\n    run(input: string): string {\n        return input + 'gamma';\n    }\n}\n";
/// Eleven body lines: the skeleton elides them, and the `return` on line 15 is the span a later call must show.
const LONG_BETA: &str = "import { Step } from './base';\n\nexport class BetaStep implements Step {\n    run(input: string): string {\n        const one = input.length + 1;\n        const two = one * 2;\n        const three = two - 3;\n        const four = three + 4;\n        const five = four * 5;\n        const six = five - 6;\n        const seven = six + 7;\n        const eight = seven * 8;\n        const nine = eight - 9;\n        const ten = nine + 10;\n        return input + 'beta' + ten;\n    }\n}\n";
const BETA_RETURN: &str = "return input + 'beta' + ten;";
const BETA_RETURN_LINE: u64 = 15;

fn rit_the_window_keeps_eight_calls_counts_all_of_them_and_the_view_keeps_four() {
    let repo = IndexedRepo::new("explore-session-window", &[("src/alpha.ts", ALPHA)]);
    let root = repo.root();
    let s = session(&engine(), root);
    let mut texts = Vec::new();
    for _ in 0..9 {
        let answer = explore(&s, root, "alphaFlow");
        assert!(!answer.is_error && answer.text.contains("alpha-body"), "{}", answer.text);
        texts.push(answer.text);
    }
    let status = snapshot(&s, root);
    assert_eq!(status["kind"], "typed", "{status}");
    let project = project_of(&status, root).unwrap();
    assert_eq!(project["callCount"], 9);
    assert_eq!(project["responseBytes"], json!(texts.iter().map(|t| utf16(t)).sum::<u64>()));
    let calls = project["calls"].as_array().unwrap();
    let indexes: Vec<u64> = calls.iter().map(|c| c["index"].as_u64().unwrap()).collect();
    assert_eq!(indexes, (2..=9).collect::<Vec<u64>>());
    for call in calls {
        let index = call["index"].as_u64().unwrap() as usize;
        assert_eq!(call["responseBytes"], json!(utf16(&texts[index - 1])), "{call}");
        let source: u64 = call["files"].as_array().unwrap().iter().map(|f| f["bytes"].as_u64().unwrap()).sum();
        assert_eq!(call["sourceBytes"], json!(source), "{call}");
    }
    let view = probe(&s, root, json!({"op": "view"}));
    let viewed = project_of(&view, root).unwrap();
    assert_eq!(viewed["callCount"], 9);
    let viewed_indexes: Vec<u64> = viewed["calls"].as_array().unwrap().iter().map(|c| c["index"].as_u64().unwrap()).collect();
    assert_eq!(viewed_indexes, (6..=9).collect::<Vec<u64>>());
}

fn rit_a_session_keeps_the_four_most_recent_projects_and_drops_the_oldest() {
    let base = TempDir::new("explore-session-five");
    let roots: Vec<_> = (0..5).map(|i| base.path.join(format!("p{i}"))).collect();
    for root in &roots {
        index_at(root, &[("src/alpha.ts", ALPHA)]);
    }
    let s = session(&engine(), &base.path);
    for root in &roots {
        assert!(explore(&s, root, "alphaFlow").text.contains("alpha-body"));
    }
    let status = snapshot(&s, &base.path);
    assert_eq!(status["kind"], "typed", "{status}");
    let kept: Vec<&str> = status["projects"].as_array().unwrap().iter().map(|p| p["projectRoot"].as_str().unwrap()).collect();
    let expected: Vec<String> = roots[1..].iter().map(|r| r.to_string_lossy().into_owned()).collect();
    assert_eq!(kept, expected, "{status}");
    assert!(project_of(&status, &roots[0]).is_none(), "{status}");
}

fn rit_a_trimmed_skeleton_answer_records_only_the_exact_lines_each_file_showed_in_its_own_section() {
    let repo = skeleton_repo("explore-session-skeleton");
    let root = repo.root();
    let s = session(&engine(), root);
    let answer = ask(&s, "explore", json!({"projectPath": root, "query": SKELETON_QUERY, "maxFiles": 12}));
    assert!(answer.text.contains("Some file sections were trimmed for size."), "{}", answer.text);
    let status = snapshot(&s, root);
    let project = project_of(&status, root).expect("the trimmed call is recorded");
    let last: &Value = project["calls"].as_array().unwrap().last().unwrap();
    let files = last["files"].as_array().unwrap();
    assert!(!files.is_empty(), "{}", answer.text);
    for file in files {
        let path = file["path"].as_str().unwrap();
        let disk = std::fs::read_to_string(root.join(path)).unwrap();
        assert_delivered_exactly(&answer.text, path, &file["ranges"], &disk);
    }
}

fn rit_a_span_the_first_answer_elided_is_shown_and_recorded_when_a_later_call_names_it() {
    with_explore_dedup(Some(OsStr::new("1")), || {
        let repo = IndexedRepo::new(
            "explore-session-unshown",
            &[("src/base.ts", BASE), ("src/alpha.ts", ALPHA_STEP), ("src/beta.ts", LONG_BETA), ("src/gamma.ts", GAMMA_STEP), ("src/pipeline.ts", PIPELINE)],
        );
        let root = repo.root();
        let beta_disk = std::fs::read_to_string(root.join("src/beta.ts")).unwrap();
        let s = session(&engine(), root);
        let first = ask(&s, "explore", json!({"projectPath": root, "query": SKELETON_QUERY, "maxFiles": 12}));
        assert!(first.text.contains("skeleton (signatures only"), "{}", first.text);
        assert!(!first.text.contains(BETA_RETURN), "{}", first.text);
        // The first record may hold no beta span at all; if it holds one, it must not claim the return line.
        let before = snapshot(&s, root);
        if let Some(file) = recorded_file(&before, root, 0, "src/beta.ts") {
            assert!(!covers_line(&file["ranges"], BETA_RETURN_LINE), "{file}");
        }
        let second = explore(&s, root, "BetaStep.run");
        assert!(!second.is_error, "{}", second.text);
        assert!(second.text.contains(BETA_RETURN), "{}", second.text);
        let pointed = pointed_at(&second.text);
        assert!(pointed.iter().all(|p| p.as_str() != "src/beta.ts"), "{}", second.text);
        assert!(pointed.iter().any(|p| p.as_str() == "src/pipeline.ts"), "{}", second.text);
        let status = snapshot(&s, root);
        for path in &pointed {
            let proof = recorded_file(&status, root, 0, path)
                .unwrap_or_else(|| panic!("{path} is pointed at with no prior record: {}", second.text));
            let disk = std::fs::read_to_string(root.join(path)).unwrap();
            assert_eq!(proof["fingerprint"], json!(file_fingerprint(&disk)), "{path}");
            assert!(!proof["ranges"].as_array().unwrap().is_empty(), "{path}");
        }
        let project = project_of(&status, root).expect("both calls are recorded");
        assert_eq!(project["calls"].as_array().unwrap().len(), 2, "{status}");
        let beta = recorded_file(&status, root, 1, "src/beta.ts").expect("the named span is delivered and recorded");
        assert_delivered_exactly(&second.text, "src/beta.ts", &beta["ranges"], &beta_disk);
        assert!(covers_line(&beta["ranges"], BETA_RETURN_LINE), "{beta}");
    });
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_the_window_keeps_eight_calls_counts_all_of_them_and_the_view_keeps_four,
        rit_a_session_keeps_the_four_most_recent_projects_and_drops_the_oldest,
        rit_a_trimmed_skeleton_answer_records_only_the_exact_lines_each_file_showed_in_its_own_section,
        rit_a_span_the_first_answer_elided_is_shown_and_recorded_when_a_later_call_names_it,
    );
}
