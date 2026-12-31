use std::collections::BTreeMap;

use ::shared::FileRecord;

use super::tally_path_extensions::tally_path_extensions;

pub(in crate::database) fn tally_by_extension<'a>(
    files: impl IntoIterator<Item = &'a FileRecord>,
) -> BTreeMap<String, usize> {
    tally_path_extensions(files.into_iter().map(|file| file.path.as_str()))
}
