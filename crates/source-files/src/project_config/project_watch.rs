#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum ProjectWatch {
    #[default]
    Absent,
    Auto,
    Filesystem,
    Vcs,
    Other(String),
}
