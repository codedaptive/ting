use std::collections::HashMap;

use super::answer_key::answer_key;
use super::node_catalog::NodeCatalog;
use ::shared::Node;

pub(super) fn answer_key_page(
    catalog: &NodeCatalog,
    groups: impl IntoIterator<Item = Vec<usize>>,
    offset: usize,
    take: usize,
    nodes_of: &dyn Fn(&[&str]) -> Result<Vec<Node>, String>,
) -> Result<Vec<usize>, String> {
    if take == 0 {
        return Ok(Vec::new());
    }
    let end = offset.saturating_add(take);
    let runs = same_path_runs(catalog, groups, offset, end);
    let tied: Vec<&str> = runs
        .iter()
        .filter(|(_, run)| run.len() > 1)
        .flat_map(|(_, run)| run.iter().map(|&at| catalog.rows[at].id.as_str()))
        .collect();
    let fetched = if tied.is_empty() {
        Vec::new()
    } else {
        nodes_of(&tied)?
    };
    let nodes: HashMap<&str, &Node> = fetched.iter().map(|n| (n.id.as_str(), n)).collect();

    let mut page = Vec::new();
    for (start, mut run) in runs {
        let is_tied = run.len() > 1;
        if is_tied {
            run.sort_by_cached_key(|&at| {
                let node = nodes.get(catalog.rows[at].id.as_str()).copied();
                (node.is_none(), node.map(answer_key))
            });
        }
        page.extend(
            run.into_iter()
                .enumerate()
                .filter(|&(i, _)| (offset..end).contains(&(start + i)))
                .map(|(_, at)| at)
                .filter(|&at| !is_tied || nodes.contains_key(catalog.rows[at].id.as_str())),
        );
    }
    Ok(page)
}

fn same_path_runs(
    catalog: &NodeCatalog,
    groups: impl IntoIterator<Item = Vec<usize>>,
    offset: usize,
    end: usize,
) -> Vec<(usize, Vec<usize>)> {
    let mut runs = Vec::new();
    let mut start = 0;
    for mut group in groups {
        if start + group.len() <= offset {
            start += group.len();
            continue;
        }
        group.sort_by_key(|&at| &catalog.rows[at].file_path);
        for run in group.chunk_by(|&a, &b| catalog.rows[a].file_path == catalog.rows[b].file_path) {
            if start < end && start + run.len() > offset {
                runs.push((start, run.to_vec()));
            }
            start += run.len();
        }
        if start >= end {
            break;
        }
    }
    runs
}
