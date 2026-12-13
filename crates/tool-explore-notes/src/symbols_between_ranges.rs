//! Distinct definitions whose start is strictly inside the gap, in source order.
use crate::ElidedSymbolRef;
pub fn symbols_between_ranges(nodes: &[ElidedSymbolRef], from_end: u32, to_start: u32) -> Vec<ElidedSymbolRef> {
    if to_start <= from_end.saturating_add(1) {
        return Vec::new();
    }
    let mut out: Vec<ElidedSymbolRef> = Vec::new();
    for n in nodes {
        if matches!(n.kind.as_str(), "import" | "export")
            || n.start_line <= from_end
            || n.start_line >= to_start
            || out.iter().any(|s| s.name == n.name)
        {
            continue;
        }
        out.push(n.clone());
    }
    out.sort_by_key(|n| n.start_line);
    out
}
