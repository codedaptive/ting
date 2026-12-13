//! `blast` from a session with a focus, and its json report, over a real git repository and index. The fork's
//! split: dependents inside the focus are listed first, the rest under `## Outside focus (N)` (render.ts `textReport`),
//! and json carries them as `outsideFocus` (blast.ts `BlastReport`, at 4fdda779).

use serde_json::{json, Value};

use crate::blast_repo::BlastRepo;

const LIB_V1: &str = "pub mod app;\npub mod web;\npub fn core(x: u32) -> u32 {\n    x + 1\n}\n";
const LIB_V2: &str = "pub mod app;\npub mod web;\npub fn core(x: u32) -> u32 {\n    x + 2\n}\n";
const APP: &str = "pub fn caller_a() -> u32 {\n    crate::core(1)\n}\n";
const WEB: &str = "pub fn caller_b() -> u32 {\n    crate::core(2)\n}\n";

/// `core` committed with its two callers, then edited in the working tree and indexed.
fn edited(label: &str) -> BlastRepo {
    let repo = BlastRepo::new(label);
    repo.write("src/lib.rs", LIB_V1);
    repo.write("src/app/mod.rs", APP);
    repo.write("src/web/mod.rs", WEB);
    repo.commit("one");
    repo.write("src/lib.rs", LIB_V2);
    repo.index();
    repo
}

fn rit_a_focus_lists_its_own_dependents_first_and_the_rest_outside_it() {
    let repo = edited("focus");
    let text = repo.blast_text(json!({}), &["src/app"]);
    let inside = text.find("  calls ← caller_a (src/app/mod.rs:L1-L3) [depth 1]").expect(&text);
    let heading = text.find("\n## Outside focus (1)\n").expect(&text);
    let outside = text.find("  calls ← caller_b (src/web/mod.rs:L1-L3) [depth 1]").expect(&text);
    assert!(inside < heading && heading < outside, "{text}");
    assert_eq!(text.lines().nth(2), Some("  impacted: 1 symbol in 1 area"), "{text}");
}

fn rit_a_focus_with_no_dependents_inside_says_so() {
    let repo = edited("focus-empty");
    repo.write("docs/notes.md", "notes\n");
    let text = repo.blast_text(json!({}), &["docs"]);
    assert!(text.contains("no indexed dependents inside this session's focus (docs)\n"), "{text}");
    assert!(text.contains("## Outside focus (2)"), "{text}");
}

fn rit_the_json_report_names_the_diff_the_seed_and_the_callers() {
    let repo = edited("json");
    let text = repo.blast_text(json!({"format": "json"}), &[]);
    let report: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(report["basis"], "working tree vs HEAD");
    assert_eq!(report["depth"], 2);
    assert_eq!(report["changed"][0]["path"], "src/lib.rs");
    assert_eq!(report["changed"][0]["status"], "modified");
    assert_eq!(report["changed"][0]["ranges"], json!([{"start": 4, "end": 4}]));
    let seeds: Vec<&str> = report["seeds"].as_array().unwrap().iter().map(|s| s["name"].as_str().unwrap()).collect();
    assert_eq!(seeds, ["core"]);
    let mut impacted: Vec<&str> =
        report["impacted"].as_array().unwrap().iter().map(|s| s["name"].as_str().unwrap()).collect();
    impacted.sort_unstable();
    assert_eq!(impacted, ["caller_a", "caller_b"]);
    assert!(report.get("outsideFocus").is_none(), "no focus, no outsideFocus: {text}");
}

fn rit_the_json_report_under_a_focus_counts_what_is_outside_it() {
    let repo = edited("json-focus");
    let text = repo.blast_text(json!({"format": "json"}), &["src/app"]);
    let report: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(report["outsideFocus"]["count"], 1, "{text}");
    assert_eq!(report["outsideFocus"]["dirs"], "src/app", "{text}");
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_a_focus_lists_its_own_dependents_first_and_the_rest_outside_it,
        rit_a_focus_with_no_dependents_inside_says_so,
        rit_the_json_report_names_the_diff_the_seed_and_the_callers,
        rit_the_json_report_under_a_focus_counts_what_is_outside_it,
    );
}
