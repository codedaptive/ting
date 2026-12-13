//! `Namespace`: the names a Dart library exports, by declaring file.

use std::collections::HashMap;

use crate::name_filter::NameFilter;

/// Per declaring file, the filters through which its top-level names get into a namespace: one of them letting a
/// name through brings it in.
pub type Namespace = HashMap<String, Vec<NameFilter>>;
