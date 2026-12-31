use std::collections::{BTreeSet, HashMap};

use crate::layer_file::OverrideCause;

pub type HideCauses<K> = HashMap<K, BTreeSet<OverrideCause>>;
