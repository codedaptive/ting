//! The edge lines of an explore text answer.
use super::EdgeLine;
use crate::scorecard::strip_marks;
use crate::transcript_body::transcript_body;

#[derive(PartialEq)]
enum Section {
    Relationships,
    Flow,
    Other,
}

/// Every edge line of the answer's stdout, in order: each `- <source> → <target>` line of the `**Relationships**`
/// section under its `**<kind>:**` group (a `- ... and <n> more` line is not an edge), and each `↓ <kind>` arrow
/// of the `**Flow (...)**` section, whose edge runs from the step above it to the step below it (an arrow above the
/// first step runs from that step to itself, as the product prints it). Any other `**...**` line ends the section.
pub fn explore_edge_lines(text: &str) -> Vec<EdgeLine> {
    let mut edges = Vec::new();
    let mut section = Section::Other;
    let mut group = String::new();
    let mut step: Option<String> = None;
    let mut arrow: Option<(usize, String)> = None;
    for (at, line) in transcript_body(text).enumerate() {
        if line.starts_with("**") {
            if section == Section::Relationships && line.ends_with(":**") {
                group = line.trim_start_matches("**").trim_end_matches(":**").to_string();
                continue;
            }
            section = if line == "**Relationships**" {
                Section::Relationships
            } else if line.starts_with("**Flow (") {
                Section::Flow
            } else {
                Section::Other
            };
            (step, arrow) = (None, None);
            continue;
        }
        match section {
            Section::Relationships => edges.extend(relationship(at + 1, &group, line)),
            Section::Flow if line.trim_start().starts_with("↓ ") => arrow = Some((at + 1, line.to_string())),
            Section::Flow => {
                let Some(name) = step_name(line) else { continue };
                if let Some((number, text)) = arrow.take() {
                    let kind = text.trim_start().trim_start_matches("↓ ").split(' ').next().unwrap_or("").to_string();
                    let source = step.clone().unwrap_or_else(|| name.clone());
                    edges.push(EdgeLine { line: number, flow: true, kind, source, target: name.clone(), text });
                }
                step = Some(name);
            }
            Section::Other => {}
        }
    }
    edges
}

/// The Relationships line `- <source> → <target>[ marks]`, or None for any other line.
fn relationship(line: usize, group: &str, text: &str) -> Option<EdgeLine> {
    let (source, rest) = text.strip_prefix("- ")?.split_once(" → ")?;
    Some(EdgeLine {
        line,
        flow: false,
        kind: group.to_string(),
        source: source.to_string(),
        target: strip_marks(rest).0,
        text: text.to_string(),
    })
}

/// The name of a Flow step line `<n>. <name> (<file>:<line>)`.
fn step_name(line: &str) -> Option<String> {
    let (number, rest) = line.split_once(". ")?;
    if number.is_empty() || !number.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some(rest.split_once(" (").map_or(rest, |(name, _)| name).to_string())
}
