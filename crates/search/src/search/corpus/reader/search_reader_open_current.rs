use std::path::Path;

use super::search_reader::SearchReader;

impl SearchReader {
    pub fn open_current(
        search_path: &Path,
        store: &dyn ::store::IndexLayer,
    ) -> Result<Option<SearchReader>, String> {
        let Some(mut reader) = SearchReader::open(search_path)? else {
            return Ok(None);
        };
        Ok(reader.is_current(store)?.then_some(reader))
    }
}
