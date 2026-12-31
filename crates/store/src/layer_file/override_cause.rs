#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum OverrideCause {
    Name(String),
    ModuleConfigurationFile(String),
    UnpairedNode(String),
}
