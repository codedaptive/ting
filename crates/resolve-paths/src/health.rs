use graph_data::GraphError;
use graph_api::IndexRead;
use index_data::units::Units;

pub(super) fn reasons(
    graph: &dyn IndexRead,
    out: &mut Units,
    unknown: std::collections::BTreeMap<String, Vec<String>>,
    names: std::collections::BTreeSet<String>,
    dynamic: usize,
    stale: Vec<String>,
) -> Result<(), GraphError> {
    for (form, sites) in unknown {
        out.reasons.push((
            "unresolved".into(),
            format!("{} unresolved {form} sites including {}", sites.len(), sites[0]),
        ));
    }
    let names: Vec<_> = names.iter().map(String::as_str).collect();
    let failed = graph.failed_references_named(&names)?;
    let missed = failed.len();
    for (r, src) in failed {
        if matches!(
            src.kind,
            shared_model::NodeKind::Function | shared_model::NodeKind::Method
        ) && matches!(
            r.reference_kind,
            shared_model::ReferenceKind::FunctionRef
                | shared_model::ReferenceKind::Edge(
                    shared_model::EdgeKind::Calls | shared_model::EdgeKind::References
                )
        ) {
            out.unbound.insert((src.file_path, r.reference_name));
        }
    }
    if missed > 0 {
        out.reasons.push((
            "unresolved".into(),
            format!("{missed} unresolved references to indexed function names"),
        ));
    }
    if dynamic > 0 {
        out.reasons.push((
            "dynamic".into(),
            format!("dynamic dispatch can reach {dynamic} methods"),
        ));
    }
    if !stale.is_empty() {
        out.reasons.push((
            "stale".into(),
            format!("{} files differ from the index including {}", stale.len(), stale[0]),
        ));
    }
    Ok(())
}
