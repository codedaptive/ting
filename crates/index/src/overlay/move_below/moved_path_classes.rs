use std::collections::BTreeSet;

#[derive(Debug, Default, PartialEq)]
pub struct MovedPathClasses {
    pub enter: BTreeSet<String>,
    pub stay: BTreeSet<String>,
    pub leave: BTreeSet<String>,
    pub inherited: BTreeSet<String>,
}
