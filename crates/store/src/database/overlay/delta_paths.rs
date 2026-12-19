use std::collections::{HashMap, HashSet};

use shared::{FileRecord, NodeKind};

use super::hidden_region::HiddenRegion;
use super::hidden_totals::HiddenTotals;
use super::overlay_base::OverlayBase;
use super::path_state::PathState;
use super::read_path_state::read_path_state;
use crate::{Store, StoreError};

pub(super) fn delta_paths(
    overlay: &Store,
    base: &dyn OverlayBase,
    region: &HiddenRegion,
    totals: &mut [HiddenTotals; 2],
) -> Result<HashMap<String, [bool; 2]>, StoreError> {
    let ids: Vec<_> = region.ids.keys().map(String::as_str).collect();
    let mut paths: HashSet<_> = region.paths.keys().cloned().collect();
    paths.extend(base.nodes_by_ids(&ids)?.into_iter().map(|node| node.file_path));
    let names: Vec<_> = paths.iter().map(String::as_str).collect();
    let files: HashMap<_, _> = base.files_by_paths(&names)?.into_iter().map(|f| (f.path.clone(), f)).collect();
    let mut content = HashMap::new();
    for path in paths {
        let file = files.get(&path);
        let live = read_path_state(overlay.rows().as_ref(), &path)?;
        let states = [region.paths.get(&path).unwrap_or(&live), &live];
        let hidden = states.map(|state| state.content_hidden(file));
        let nodes = base.nodes_by_file(&path)?;
        let ids: Vec<_> = nodes.iter().map(|node| node.id.as_str()).collect();
        let local: HashSet<_> = overlay.nodes_by_ids(&ids)?.into_iter().map(|node| node.id).collect();
        let mut symbols = false;
        let mut replaced = [true; 2];
        for node in nodes {
            let present = local.contains(&node.id);
            let masks = [region.ids.get(&node.id).copied().unwrap_or(present), present];
            for i in 0..2 {
                if hidden[i] || masks[i] {
                    *totals[i].nodes.entry(node.kind).or_default() += 1;
                }
                if node.kind != NodeKind::File {
                    symbols = true;
                    replaced[i] &= masks[i];
                }
            }
            content.insert(node.id, hidden);
        }
        if let Some(file) = file {
            for i in 0..2 {
                count_file(&mut totals[i], file, states[i], symbols, replaced[i]);
            }
        }
    }
    Ok(content)
}

fn count_file(totals: &mut HiddenTotals, file: &FileRecord, state: &PathState, symbols: bool, replaced: bool) {
    if !state.shadowed() {
        if symbols && replaced && file.node_count <= 1 {
            *totals.parsed.entry(file.language).or_default() += 1;
        }
        return;
    }
    *totals.files.entry(file.language).or_default() += 1;
    *totals.parsed_files.entry(file.language).or_default() += 1;
    if file.node_count > 1 || symbols {
        *totals.parsed.entry(file.language).or_default() += 1;
    }
    if symbols && !state.content_hidden(Some(file)) {
        if let Some(stat) = state.record.as_ref().filter(|f| f.node_count <= 1) {
            *totals.parsed.entry(stat.language).or_default() -= 1;
        }
    }
}
