use super::refresh_view::refresh_view;
use super::search_reader::SearchReader;

impl SearchReader {
    pub fn store_revision(&mut self) -> Option<u64> {
        let meta = refresh_view(
            &self.sidecar,
            self.identity,
            self.rows.as_ref(),
            &mut self.view,
        )
        .ok()?
        .meta;
        meta.store_revision.filter(|_| meta.content_basis)
    }
}
