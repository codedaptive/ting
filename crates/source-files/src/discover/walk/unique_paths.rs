use std::collections::HashSet;

#[derive(Debug, Default)]
pub(in crate::discover) struct UniquePaths {
    pub(in crate::discover) held: HashSet<String>,
    pub(in crate::discover) order: Vec<String>,
}
