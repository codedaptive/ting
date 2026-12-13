//! Data needed to render a graph command in either CLI format.

use super::collected_definition::CollectedDefinition;

pub struct GraphAnswer<'a> {
    pub command: &'a str,
    pub symbol: &'a str,
    pub file: Option<&'a str>,
    pub filtered_out: bool,
    pub note: Option<String>,
    pub collected: Vec<CollectedDefinition>,
    pub union: CollectedDefinition,
    pub number: f64,
}
