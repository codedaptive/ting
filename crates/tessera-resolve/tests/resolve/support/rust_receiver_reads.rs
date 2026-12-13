//! Test-only reads for the typed-receiver suites (`rust_receivers_*.rs`), over `Graph`: the fork's `callsFrom` shape
//! (the `file@line` of each `calls` target out of the nodes of a file named as given), its `callsAt` shapes (each
//! `calls` edge made on a line, read as its target's qualified name with `resolvedBy` and, where asked, `refName`; or
//! as `qualifiedName@file:line`).

use ::shared_model::EdgeKind;
use ::shared_model::Provenance;

use super::e2e::Graph;

impl Graph {
    /// `file@line` of each `calls` target out of every node of `file` named `name`, sorted and once each.
    pub fn calls_at(&self, file: &str, name: &str) -> Vec<String> {
        let mut out: Vec<String> = self
            .out_of(
                |n| n.file_path == file && n.name == name,
                &[EdgeKind::Calls],
            )
            .into_iter()
            .map(|(_, t)| format!("{}@{}", t.file_path, t.start_line))
            .collect();
        out.sort();
        out.dedup();
        out
    }

    /// `qualifiedName@file:line` of each `calls` edge made on `line` out of the nodes of `file`, sorted and once each.
    pub fn call_targets_on_line(&self, file: &str, line: u32) -> Vec<String> {
        let mut out: Vec<String> = self
            .all_edges()
            .iter()
            .filter(|e| e.kind == EdgeKind::Calls && e.line == Some(line))
            .filter_map(|e| {
                let from = self.nodes().iter().find(|n| n.id == e.source)?;
                let to = self.nodes().iter().find(|n| n.id == e.target)?;
                (from.file_path == file)
                    .then(|| format!("{}@{}:{}", to.qualified_name, to.file_path, to.start_line))
            })
            .collect();
        out.sort();
        out.dedup();
        out
    }

    /// `file@line` of each `calls` target out of the nodes of `file` named `name` that start on `start_line` (the fork's
    /// `callsFrom(file, fn, line)`).
    pub fn calls_at_start(&self, file: &str, name: &str, start_line: u32) -> Vec<String> {
        let mut out: Vec<String> = self
            .out_of(
                |n| n.file_path == file && n.name == name && n.start_line == start_line,
                &[EdgeKind::Calls],
            )
            .into_iter()
            .map(|(_, t)| format!("{}@{}", t.file_path, t.start_line))
            .collect();
        out.sort();
        out.dedup();
        out
    }

    /// `kind qualifiedName file@line` of each edge of any kind made on `line` out of the nodes of `file` whose target is
    /// named `name`, sorted and once each (the fork's `targetsOn`).
    pub fn targets_on(&self, file: &str, line: u32, name: &str) -> Vec<String> {
        let mut out: Vec<String> = self
            .all_edges()
            .iter()
            .filter(|e| e.line == Some(line))
            .filter_map(|e| {
                let from = self.nodes().iter().find(|n| n.id == e.source)?;
                let to = self.nodes().iter().find(|n| n.id == e.target)?;
                (from.file_path == file && to.name == name).then(|| {
                    format!(
                        "{} {} {}@{}",
                        to.kind.as_str(),
                        to.qualified_name,
                        to.file_path,
                        to.start_line
                    )
                })
            })
            .collect();
        out.sort();
        out.dedup();
        out
    }

    /// `qualifiedName resolvedBy` of each `calls` edge made on `line` out of the nodes of `file`, sorted and once each.
    pub fn calls_on_line(&self, file: &str, line: u32) -> Vec<String> {
        self.sorted_call_fields(file, line, false)
    }

    /// As `calls_on_line`, with the edge's `refName` after `resolvedBy` (the fork's `callsAt` of the chain suites).
    pub fn calls_on_line_with_ref(&self, file: &str, line: u32) -> Vec<String> {
        self.sorted_call_fields(file, line, true)
    }

    /// The `calls` edges on `line` out of `file`, each as `qualifiedName resolvedBy [refName]`, heuristic edges left
    /// out. A missing metadata field reads `undefined`, as the fork's `String()` of it does.
    fn sorted_call_fields(&self, file: &str, line: u32, with_ref: bool) -> Vec<String> {
        let mut out: Vec<String> = self
            .all_edges()
            .iter()
            .filter(|e| e.kind == EdgeKind::Calls && e.line == Some(line))
            .filter(|e| !matches!(e.provenance, Some(Provenance::Heuristic)))
            .filter_map(|e| {
                let from = self.nodes().iter().find(|n| n.id == e.source)?;
                if from.file_path != file {
                    return None;
                }
                let to = self.nodes().iter().find(|n| n.id == e.target)?;
                let field = |key: &str| {
                    e.metadata
                        .as_ref()
                        .and_then(|m| m.get(key))
                        .and_then(|v| v.as_str())
                        .unwrap_or("undefined")
                        .to_string()
                };
                let mut row = format!("{} {}", to.qualified_name, field("resolvedBy"));
                if with_ref {
                    row = format!("{row} {}", field("refName"));
                }
                Some(row)
            })
            .collect();
        out.sort();
        out.dedup();
        out
    }
}
