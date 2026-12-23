use super::old_file_view::OldFileView;

impl OldFileView<'_> {
    pub(super) fn replace_path(&self, mut files: Vec<String>, include: bool) -> Vec<String> {
        files.retain(|file| file != self.path);
        if include && self.has_old_state() {
            let index = files.partition_point(|file| file.as_str() < self.path);
            files.insert(index, self.path.to_owned());
        }
        files
    }
}
