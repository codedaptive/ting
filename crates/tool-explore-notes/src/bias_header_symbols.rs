//! Elided definitions precede frequent filler names in a bounded file header.
use crate::{ElidedSymbolRef, HeaderSymbols};
use shared_text::locale_compare;
pub fn bias_header_symbols(symbols: &[String], elided: &[ElidedSymbolRef], cap: usize) -> HeaderSymbols {
    let mut counts: Vec<(String, usize)> = Vec::new();
    for s in symbols {
        if let Some((_, n)) = counts.iter_mut().find(|(label, _)| label == s) {
            *n += 1;
        } else {
            counts.push((s.clone(), 1));
        }
    }
    for e in elided {
        let label = format!("{}({})", e.name, e.kind);
        if !counts.iter().any(|(s, _)| s == &label) {
            counts.push((label, 1));
        }
    }
    let rank = |label: &str| {
        let name = label.split('(').next().unwrap_or(label);
        elided.iter().position(|e| label == format!("{}({})", e.name, e.kind) || name == e.name)
    };
    counts.sort_by(|(a, ca), (b, cb)| {
        let (ra, rb) = (rank(a), rank(b));
        rb.is_some()
            .cmp(&ra.is_some())
            .then(cb.cmp(ca))
            .then(ra.unwrap_or(9999).cmp(&rb.unwrap_or(9999)))
            .then_with(|| locale_compare(a, b))
    });
    let omitted = counts.len().saturating_sub(cap);
    HeaderSymbols { shown: counts.into_iter().take(cap).map(|(s, _)| s).collect(), omitted }
}
