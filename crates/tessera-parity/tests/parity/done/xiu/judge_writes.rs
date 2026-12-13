//! Done 11's write row: Ting writes no file of the project (SPEC-ting-xiu.md:43), judged on the project tree outside
//! the index folder `.ccting/`, whose writes `D-index-writes` reports instead.
use super::{judged, manifest_changes, XiuAnswers, XiuOwner, XiuVerdict};

/// The digest pairs that bracket only Ting's calls: the read calls, the calls after edit 1, the calls after edit 2.
const PAIRS: [(&str, &str); 3] = [
    ("tree.before", "tree.after_reads"),
    ("tree.after_edit1", "tree.after_stale"),
    ("tree.after_edits", "tree.after_all"),
];

/// `W1-tree`: each pair's digests are equal. A failing pair names the paths whose manifest lines differ.
pub fn judge_writes(answers: &XiuAnswers) -> Vec<XiuVerdict> {
    vec![judged("W1-tree", ":43", XiuOwner::Writes, tree(answers))]
}

fn tree(answers: &XiuAnswers) -> Result<String, String> {
    let fact = |key: &str| answers.facts.get(key).ok_or_else(|| format!("no fact {key}"));
    let mut said = Vec::new();
    let mut failed = false;
    for (before, after) in PAIRS {
        if fact(before)? == fact(after)? {
            said.push(format!("{before} = {after}"));
            continue;
        }
        failed = true;
        let manifest = |key: &str| answers.manifests.get(key).map(String::as_str).unwrap_or("");
        let (added, changed, removed) = manifest_changes(manifest(before), manifest(after));
        let paths = [added, changed, removed].concat();
        said.push(format!("{before} differs from {after}: {}", paths.join(", ")));
    }
    let answer = said.join("; ");
    if failed {
        Err(answer)
    } else {
        Ok(answer)
    }
}
