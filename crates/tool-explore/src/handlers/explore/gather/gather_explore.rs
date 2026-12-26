//! Path pinning, context retrieval and focus-safe named seeding for one explore call.
use super::{explore_file_exists, normalize_query_spelling, seed_explore_names, ExploreGather};
use ::shared::NodeKind;
use crate::explore::context::find_relevant_context;
use crate::explore::context::FindRelevantContextOptions;
use ::graph::graph::cobol_copybooks::find_named_copybooks;
use ::graph::graph::reader::GraphReader;
use ::tool_support::folder::is_outside_index;
use ::tool_support::handlers::focus::in_focus;
use ::tool_support::handlers::symbols::find_all_symbols;
use ::tool_support::project::IndexedProject;
use ::search::search::paths::extract_query_paths;
use ::search::search::paths::QueryPathOptions;
use std::collections::{HashMap, HashSet};
pub(crate) fn gather_explore(
    project: &IndexedProject,
    raw_query: &str,
    max_files: usize,
    prefixes: Option<&[String]>,
) -> Result<ExploreGather, String> {
    let paths = project
        .graph()
        .all_files()
        .into_iter()
        .map(|f| f.path)
        .collect::<Vec<_>>();
    let path_error = std::cell::RefCell::new(None);
    let exists = |rel: &str| match explore_file_exists(project, rel) {
        Ok(found) => found,
        Err(error) => {
            path_error.borrow_mut().get_or_insert(error);
            false
        }
    };
    let symbols = |name: &str| {
        find_all_symbols(project, name)
            .nodes
            .into_iter()
            .filter(|n| !matches!(n.kind, NodeKind::Import | NodeKind::Export | NodeKind::File))
            .map(|n| n.file_path)
            .collect::<Vec<_>>()
    };
    let pins = extract_query_paths(
        raw_query,
        &paths,
        &QueryPathOptions {
            max_pins: Some(max_files),
            exists_on_disk: Some(&exists),
            symbol_files: Some(&symbols),
            ..Default::default()
        },
    );
    if let Some(error) = path_error.into_inner() {
        return Err(error);
    }
    let query = normalize_query_spelling(raw_query)?;
    let match_query = normalize_query_spelling(&pins.stripped_query)?;
    let found = find_relevant_context(
        project,
        &match_query,
        &FindRelevantContextOptions {
            search_limit: 8,
            traversal_depth: 3,
            max_nodes: 200,
            min_score: 0.2,
            ..Default::default()
        },
    )?;
    let (outside_paths, unresolved_paths) = pins
        .unresolved_path_spans
        .into_iter()
        .partition(|p| is_outside_index(project, p));
    let mut g = ExploreGather {
        query,
        match_query,
        subgraph: found.subgraph,
        pinned: pins.pinned_files,
        unresolved_paths,
        outside_paths,
        anchors: pins.line_anchors,
        anchor_spans: HashMap::new(),
        set_aside_note: String::new(),
        exact_ids: HashSet::new(),
        named_ids: HashSet::new(),
        tier_ids: HashSet::new(),
        tier_order: Vec::new(),
        named_type_files: HashSet::new(),
        glue_ids: HashSet::new(),
        unresolved_names: Vec::new(),
        focus_dropped: false,
        low_confidence: found.low_confidence,
    };
    let before = g.pinned.len();
    g.pinned.retain(|p| in_focus(p, prefixes));
    g.focus_dropped |= g.pinned.len() < before;
    g.anchors.retain(|a| in_focus(&a.file, prefixes));
    for aside in pins.set_aside_matches {
        let files = aside
            .files
            .into_iter()
            .filter(|p| in_focus(p, prefixes))
            .collect::<Vec<_>>();
        if files.is_empty() {
            continue;
        }
        let which = if files.len() <= 2 {
            files
                .iter()
                .map(|p| format!("`{p}`"))
                .collect::<Vec<_>>()
                .join(", ")
        } else {
            format!("{} other `{}` files", files.len(), aside.span)
        };
        g.set_aside_note.push_str(&format!(
            " Not pinned: {which}, which define{} none of the named symbols.",
            if files.len() == 1 { "s" } else { "" }
        ));
    }
    for cb in find_named_copybooks(project.graph(), &g.match_query) {
        for file in cb.files {
            if g.pinned.len() >= max_files {
                break;
            }
            if in_focus(&file.file_path, prefixes) && !g.pinned.contains(&file.file_path) {
                g.pinned.push(file.file_path);
            }
        }
    }
    for path in &g.pinned {
        for n in project
            .graph()
            .nodes_by_file(path)
            .into_iter()
            .filter(|n| !matches!(n.kind, NodeKind::File | NodeKind::Import | NodeKind::Export))
            .take(300)
        {
            g.subgraph.insert(n);
        }
    }
    super::expand_explore_anchors(project, &mut g);
    super::focus_explore_gather(&mut g, prefixes);
    super::add_explore_glue(project, &mut g);
    seed_explore_names(project, &mut g, prefixes)?;
    if let Some(e) = project.graph().take_error() {
        return Err(e.to_string());
    }
    Ok(g)
}
