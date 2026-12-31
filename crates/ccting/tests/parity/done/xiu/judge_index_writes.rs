//! Done 11's index diagnostic: whether the read calls wrote the index. An index write is reported, not failed, since
//! SPEC-ting-xiu.md:43 covers the project's own files, not the index folder `.ccting/`.
use super::{manifest_changes, XiuAnswers, XiuOutcome, XiuOwner, XiuVerdict};

const BEFORE: &str = "index.after_list";
const AFTER: &str = "index.after_reads";

/// `D-index-writes`, always a diagnostic with its owner shown: `index unchanged by the read calls` when
/// `index.after_list` = `index.after_reads`, else `the read calls wrote the index: added <files>, changed <files>`
/// (`, removed <files>` when any went) from the two index manifests, paths space-separated and `none` for an empty
/// list. A missing digest is said as such.
pub fn judge_index_writes(answers: &XiuAnswers) -> Vec<XiuVerdict> {
    vec![XiuVerdict {
        id: "D-index-writes".to_string(),
        spec_line: "diagnostic",
        outcome: XiuOutcome::Diagnostic,
        answer: answer(answers),
        owner: XiuOwner::IndexWrites,
    }]
}

fn answer(answers: &XiuAnswers) -> String {
    let (Some(before), Some(after)) = (answers.facts.get(BEFORE), answers.facts.get(AFTER)) else {
        return format!("no fact {BEFORE} or {AFTER}");
    };
    if before == after {
        return "index unchanged by the read calls".into();
    }
    let manifest = |key: &str| answers.manifests.get(key).map(String::as_str).unwrap_or("");
    let (added, changed, removed) = manifest_changes(manifest(BEFORE), manifest(AFTER));
    let list = |paths: &[String]| if paths.is_empty() { "none".to_string() } else { paths.join(" ") };
    let mut said = format!("the read calls wrote the index: added {}, changed {}", list(&added), list(&changed));
    if !removed.is_empty() {
        said.push_str(&format!(", removed {}", list(&removed)));
    }
    said
}
