use crate::ExploreFileGroup;

pub(crate) fn compare_explore_files(
    a: &ExploreFileGroup,
    b: &ExploreFileGroup,
    pinned: &[String],
    max_graph: f64,
    multiterm: bool,
) -> std::cmp::Ordering {
    let pins = b.meta.pinned.cmp(&a.meta.pinned);
    if !pins.is_eq() {
        return pins;
    }
    if a.meta.pinned {
        return pinned.iter().position(|p| p == &a.path).cmp(&pinned.iter().position(|p| p == &b.path));
    }
    let named = b.meta.named.cmp(&a.meta.named);
    if !named.is_eq() {
        return named;
    }
    let corr = |f: &ExploreFileGroup| multiterm && f.meta.term_hits >= 2 && (f.meta.entry || f.meta.central);
    let c = corr(b).cmp(&corr(a));
    if !c.is_eq() {
        return c;
    }
    if (a.meta.graph_score - b.meta.graph_score).abs() > max_graph * 0.01 {
        return b.meta.graph_score.total_cmp(&a.meta.graph_score);
    }
    b.meta
        .term_hits
        .cmp(&a.meta.term_hits)
        .then(a.meta.low_value.cmp(&b.meta.low_value))
        .then(a.meta.generated.cmp(&b.meta.generated))
        .then(b.meta.score.total_cmp(&a.meta.score))
        .then(b.nodes.len().cmp(&a.nodes.len()))
}
