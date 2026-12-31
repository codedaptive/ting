use super::old_file_view::OldFileView;

impl OldFileView<'_> {
    pub(super) fn has_old_state(&self) -> bool {
        !self.before.is_empty() || self.text.is_some()
    }
}
