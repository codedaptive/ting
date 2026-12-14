//! `seeds_for_file`: the symbols that own a changed file's code lines, and whether the file itself is a seed.

use blast_store_api::BlastStore;
use super::file_seeds::FileSeeds;
use super::innermost::innermost;
use super::segment_owners::segment_owners;
use super::set_aside_lines::set_aside_lines;
use super::span::Span;
use super::span_bounds::span_bounds;
use ::search::search::is_js_whitespace;
use store::StoreError;
use tool_support::queries_shared::{ChangedFile, Hunk, LineRange};

/// The fork's `seedsForFile` (blast.ts:194-260): the symbols that own the code lines of `file`'s changed ranges,
/// and whether the file node is a seed.
///
/// Within a range, the lines `set_aside_lines` names are not counted; every other line, comments included,
/// counts as code: a line's text cannot distinguish comments from code across languages, so a comment line
/// between symbols seeds the file. A pure deletion at line s belongs to the innermost symbols containing both s
/// and s+1. With no such owner it seeds the file, unless the hunk removed at least one line and every removed
/// line is blank; such an all-blank deletion with no spanning symbol seeds nothing (a documented limit). A file
/// with no ranges (a rename without content changes) seeds the file. A range's hunk is the hunk at its index,
/// used only when its start and end equal the range's.
pub fn seeds_for_file(
    store: &dyn BlastStore,
    file: &ChangedFile,
) -> Result<FileSeeds, StoreError> {
    let mut seeds = FileSeeds {
        symbols: Vec::new(),
        file: file.ranges.is_empty(),
    };
    for (i, range) in file.ranges.iter().enumerate() {
        let hunk = file
            .hunks
            .get(i)
            .filter(|h| h.range.start == range.start && h.range.end == range.end);
        let spans: Vec<Span> = store
            .symbols_overlapping(&file.path, range.start, range.end)?
            .into_iter()
            .filter_map(|node| {
                span_bounds(&node.span).map(|(start, end)| Span { node, start, end })
            })
            .collect();
        let owned = if range.deletion {
            deletion_owners(&spans, range, hunk)
        } else {
            segment_owners(spans, range, &set_aside_lines(hunk, range))
        };
        seeds.file |= owned.file;
        for node in owned.symbols {
            seeds.add(node);
        }
    }
    Ok(seeds)
}

/// The owners of a pure deletion after line `range.start`: the innermost symbols spanning both sides of the gap,
/// else the file, unless the deletion removed only blank lines.
fn deletion_owners(spans: &[Span], range: &LineRange, hunk: Option<&Hunk>) -> FileSeeds {
    let spanning: Vec<&Span> = spans
        .iter()
        .filter(|s| s.start <= range.start && s.end >= range.start + 1)
        .collect();
    let owners = innermost(&spanning);
    FileSeeds {
        file: owners.is_empty() && !hunk.is_some_and(removed_only_blank),
        symbols: owners.into_iter().map(|s| s.node.clone()).collect(),
    }
}

/// True when `hunk` removed at least one line and every removed line is blank (blast.ts:210-215). A hunk
/// `apply_hunks` read counts every removed line; one built by hand is judged on the text it carries, all of it
/// kept, at least one line, every line a blank `-` line.
fn removed_only_blank(hunk: &Hunk) -> bool {
    match &hunk.shape {
        Some(shape) => shape.removed > 0 && shape.removed_all_blank,
        None => {
            hunk.dropped == 0
                && !hunk.lines.is_empty()
                && hunk
                    .lines
                    .iter()
                    .all(|l| l.sign == '-' && l.text.chars().all(is_js_whitespace))
        }
    }
}
