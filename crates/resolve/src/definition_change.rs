use ::shared::Node;

#[derive(Debug, Clone, PartialEq)]
pub struct DefinitionChange {
    pub path: String,
    pub before: Vec<Node>,
    pub after: Vec<Node>,
    pub before_text: Option<String>,
}
