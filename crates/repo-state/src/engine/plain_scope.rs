use crate::Revision;

pub struct PlainScope {
    pub recorded: Revision,
    pub previous: Vec<String>,
}
