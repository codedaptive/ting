use blast_store_api::IncomingEdge;
mod test_support;
use crate::test_support::{changed, node};
use blast_store_fake::FakeStore;
use tool_blast_radius::{blast_radius, AreaTests};
use tool_support::queries_shared::{ChangeStatus, ChangedFile, Hunk, HunkLine, HunkShape, LineRange};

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
    blast_radius(s, vec![f], "HEAD", Some(1), false)
        .unwrap()
        .seeds
        .iter()
        .map(|s| s.node.id.clone())
        .collect()
}
fn edge(source: &str, target: &str, questionable: bool) -> IncomingEdge {
    IncomingEdge {
        source: source.into(),
        target: target.into(),
        kind: "calls".into(),
        questionable,
    }
}

mod areas;
mod deletions;
mod labels;
mod ownership;
mod walk;

mod edges;
mod grouping;
