//! `LayeredStore::layered_parsed_file_counts`: `(language, files, parsed)` over a stack.

use shared_model::Language;
use shared_model::NodeKind;
use std::collections::BTreeSet;
use store_kit::StoreError;
use store_shadow::ShadowedReads;
use store_shadow::Stack;

/// The base's counts, less each base file at a path the overlay shadows (one `file_by_path` per shadowed path:
/// the hidden edges and references `hidden_rows` would also read do not bear on these counts), plus the
/// overlay's; languages left with no file are dropped, the rest ordered by the language's text as
/// `Store::parsed_file_counts` is. A hidden base file was parsed when its `node_count > 1` or a base node other
/// than its file node lies in it (`ShadowedReads::nodes` at a content-shadowed path; the base's `nodes_by_file`
/// at a stat path, whose base nodes stay visible), the rule `Store::parsed_file_counts` counts by. A stat path's
/// overlay record has no overlay nodes, so the overlay counts it parsed by its `node_count` alone; when the
/// base's visible nodes make it parsed and its `node_count` does not, it is counted parsed once more under the
/// record's language, as a single index counts the record over the nodes it kept. A base file at a path the
/// overlay does not shadow that holds a node the overlay replaces (`ShadowedReads::replaced`: one id at two
/// paths, which only a synthetic id can be) is counted parsed once less when the base counts it parsed and the
/// merged view does not: its `node_count > 1` or a base node other than its file node still lies in it once the
/// rows the shadow hides (`hides_node_row`) are left out, as a single index counts it after moving the node away.
pub fn layered_parsed_file_counts(layer: &Stack) -> Result<Vec<(Language, usize, usize)>, StoreError> {
    let shadow = layer.shadowed_reads()?;
    let mut counts = layer.base.parsed_file_counts()?;
    let mut stat_parsed = Vec::new();
    for path in &shadow.paths {
        let Some(file) = layer.base.file_by_path(path)? else { continue };
        let symbols = if shadow.hides_content(path) {
            shadow.nodes.iter().any(|node| node.file_path == file.path && node.kind != NodeKind::File)
        } else {
            let symbols = layer.base.nodes_by_file(path)?.iter().any(|node| node.kind != NodeKind::File);
            stat_parsed.extend(stat_record_parsed(layer, path, symbols)?);
            symbols
        };
        if let Some(entry) = counts.iter_mut().find(|entry| entry.0 == file.language) {
            entry.1 = entry.1.saturating_sub(1);
            entry.2 = entry.2.saturating_sub(usize::from(file.node_count > 1 || symbols));
        }
    }
    for (language, files, parsed) in layer.overlay.parsed_file_counts()? {
        match counts.iter_mut().find(|entry| entry.0 == language) {
            Some(entry) => {
                entry.1 += files;
                entry.2 += parsed;
            }
            None => counts.push((language, files, parsed)),
        }
    }
    for language in stat_parsed {
        if let Some(entry) = counts.iter_mut().find(|entry| entry.0 == language) {
            entry.2 += 1;
        }
    }
    for language in replaced_unparsed(layer, &shadow)? {
        if let Some(entry) = counts.iter_mut().find(|entry| entry.0 == language) {
            entry.2 = entry.2.saturating_sub(1);
        }
    }
    counts.retain(|entry| entry.1 > 0);
    counts.sort_by(|a, b| a.0.as_str().cmp(b.0.as_str()));
    Ok(counts)
}

/// The language of the overlay's stat record at `path` when the base's visible nodes make it parsed (`symbols`)
/// and its own `node_count` does not, the one case the overlay's own count misses.
fn stat_record_parsed(layer: &Stack, path: &str, symbols: bool) -> Result<Option<Language>, StoreError> {
    if !symbols {
        return Ok(None);
    }
    Ok(layer.overlay.file_by_path(path)?.filter(|record| record.node_count <= 1).map(|record| record.language))
}

/// The language of each base file at a path the overlay does not shadow that the base counts parsed and the merged
/// view does not, once the node rows `shadow` hides there are left out: the files a replaced node leaves.
fn replaced_unparsed(layer: &Stack, shadow: &ShadowedReads) -> Result<Vec<Language>, StoreError> {
    let paths: BTreeSet<&str> = shadow
        .replaced
        .iter()
        .map(|node| node.file_path.as_str())
        .filter(|path| !shadow.paths.contains(*path))
        .collect();
    let mut unparsed = Vec::new();
    for path in paths {
        let Some(file) = layer.base.file_by_path(path)? else { continue };
        if file.node_count > 1 {
            continue;
        }
        let nodes = layer.base.nodes_by_file(path)?;
        let symbols: Vec<&str> =
            nodes.iter().filter(|node| node.kind != NodeKind::File).map(|node| node.id.as_str()).collect();
        if !symbols.is_empty() && symbols.iter().all(|id| shadow.hides_node_row(id)) {
            unparsed.push(file.language);
        }
    }
    Ok(unparsed)
}
