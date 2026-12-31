use shared::FileRecord;

#[derive(Default)]
pub(super) struct PathState {
    pub tombstoned: bool,
    pub record: Option<FileRecord>,
    pub has_nodes: bool,
}
