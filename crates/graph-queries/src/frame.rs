//! `Frame`: one node on the work stack of find_file_cycles's strongly-connected-components walk.

/// One node being walked: its id and the next of its targets to follow.
pub(super) struct Frame {
    pub(super) id: usize,
    pub(super) at: usize,
}
