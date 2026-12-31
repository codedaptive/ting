use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use ::store::layer_file::LayerBelow;
use ::store::OverlayBase;

pub struct GraphMove<'a> {
    pub below_then: &'a dyn OverlayBase,
    pub below_now: &'a dyn OverlayBase,
    pub chain_then: &'a [LayerBelow],
    pub chain_now: &'a [LayerBelow],
    pub blobs_then: &'a BTreeMap<String, String>,
    pub blobs_now: &'a BTreeMap<String, String>,
    pub blobs_own: &'a BTreeMap<String, String>,
    pub tree: &'a Path,
    pub in_scope: &'a BTreeSet<String>,
}
