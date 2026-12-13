//! Keep the first form/key site and count repeats without changing site order.
use crate::BoundaryMatch;
pub(super) fn record_boundary(out: &mut Vec<BoundaryMatch>, site: BoundaryMatch) {
    if let Some(prior) = out.iter_mut().find(|p| p.form == site.form && p.key == site.key) {
        prior.more_sites = Some(prior.more_sites.unwrap_or(0).saturating_add(1));
    } else {
        out.push(site);
    }
}
