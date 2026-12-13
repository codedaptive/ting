use serde::{Deserialize, Serialize};

/// The kind of a registered root's index.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(into = "String", try_from = "String")]
pub enum ProjectKind {
    /// An index of its own.
    Index,
    /// A layer over its base's index.
    Overlay,
}

impl From<ProjectKind> for String {
    fn from(kind: ProjectKind) -> Self {
        match kind {
            ProjectKind::Index => "index",
            ProjectKind::Overlay => "overlay",
        }
        .to_owned()
    }
}

/// `"index"` and `"overlay"` map to their kinds; any other value is an error naming it.
impl TryFrom<String> for ProjectKind {
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        match value.as_str() {
            "index" => Ok(ProjectKind::Index),
            "overlay" => Ok(ProjectKind::Overlay),
            _ => Err(format!("unknown project kind {value:?}")),
        }
    }
}
