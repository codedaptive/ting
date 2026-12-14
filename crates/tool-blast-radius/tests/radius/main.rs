mod test_support;
use crate::test_support::{changed, node};
use project_fake::Observed as FakeStore;
use shared_model::Edge;
use tool_support_edges::store_over;
use tool_blast_radius::{blast_radius, AreaTests};
use tool_support_diff::{ChangeStatus, ChangedFile, Hunk, HunkLine, HunkShape, LineRange};

fn store() -> FakeStore {
    FakeStore {
        nodes: vec![
            node("file", "src/a.rs", "file", "L1-L9"),
            node("outer", "src/a.rs", "class", "L1-L9"),
            node("inner", "src/a.rs", "method", "L3-L5"),
        ],
        ..Default::default()
    }
}
fn range(start: u32, end: u32, deletion: bool) -> LineRange {
    LineRange { start, end, deletion }
}
fn with_hunk(r: LineRange, lines: Vec<HunkLine>, shape: Option<HunkShape>, dropped: u32) -> ChangedFile {
    let mut f = changed("src/a.rs");
    f.ranges.push(r);
    f.hunks.push(Hunk {
        range: r,
        lines,
        shape,
        dropped,
    });
    f
}
fn line(n: Option<u32>, sign: char, text: &str) -> HunkLine {
    HunkLine {
        n,
        sign,
        text: text.into(),
    }
}
fn seeds(s: &FakeStore, f: ChangedFile) -> Vec<String> {
    blast_radius(&store_over(s), vec![f], "HEAD", Some(1), false)
        .unwrap()
        .seeds
        .iter()
        .map(|s| s.node.id.clone())
        .collect()
}
fn edge(source: &str, target: &str, questionable: bool) -> Edge {
    let evidence = if questionable { serde_json::json!({"resolvedBy":"fuzzy"}) } else { serde_json::Value::Null };
    project_fake::edge(source, target, evidence, 1)
}

mod areas;
mod deletions;
mod labels;
mod ownership;
mod walk;

mod edges;
mod grouping;
