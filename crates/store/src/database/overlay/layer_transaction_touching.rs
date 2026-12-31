use persistence_kit::RowStore;

use super::clear_hidden_totals::clear_hidden_totals;
use super::hidden_stamp::HiddenStamp;
use super::hidden_totals_delta::hidden_totals_delta;
use super::layered_store::LayeredStore;
use super::read_hidden_totals::read_hidden_totals;
use super::recording_rows::RecordingRows;
use super::write_hidden_totals::write_hidden_totals;
use crate::database::search::read_counter::read_counter;
use crate::schema::BASE_CONTENT_REVISION_KEY;
use crate::StoreError;

impl LayeredStore {
    pub(super) fn layer_transaction_touching<T>(
        &self,
        work: impl FnOnce(&dyn RowStore) -> Result<T, StoreError>,
    ) -> Result<(T, std::collections::BTreeSet<String>), StoreError> {
        let (value, _, _) = self.overlay.write_transaction_settled(
            Some(&*self.base),
            |rows| {
                let pin = read_counter(rows, BASE_CONTENT_REVISION_KEY)?;
                let content = self.overlay.content_revision()?;
                let chain = self.base.content_chain().ok();
                let stored = read_hidden_totals(rows)?.filter(|(stamp, _)| {
                    stamp.content == content
                        && chain.as_ref() == Some(&stamp.chain)
                        && pin.as_ref() == stamp.chain.first()
                });
                let mut recording = RecordingRows::new(rows, stored.is_some());
                let value = work(&recording)?;
                Ok(((value, recording.take_tables()), stored, recording.finish()))
            },
            |rows, (_, stored, region), content| {
                let pin = read_counter(rows, BASE_CONTENT_REVISION_KEY)?;
                let Some(chain) = self.base.content_chain().ok().filter(|c| c.first() == pin.as_ref()) else {
                    return clear_hidden_totals(rows);
                };
                let totals = match stored {
                    Some((stamp, prior)) if stamp.chain == chain && !region.gave_up => {
                        let mut totals = prior.clone();
                        totals.add(&hidden_totals_delta(&self.overlay, &*self.base, region)?);
                        totals
                    }
                    _ => self.full_hidden_totals()?,
                };
                write_hidden_totals(rows, &HiddenStamp { content, chain }, &totals)
            },
        )?;
        Ok(value)
    }
}
