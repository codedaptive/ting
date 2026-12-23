use persistence_kit::RowStore;

use super::clear_hidden_totals::clear_hidden_totals;
use super::hidden_totals_delta::hidden_totals_delta;
use super::layered_store::LayeredStore;
use super::read_hidden_totals::read_hidden_totals;
use super::recording_rows::RecordingRows;
use super::write_hidden_totals::write_hidden_totals;
use super::written_keys::WrittenKeys;
use crate::database::search::read_counter::read_counter;
use crate::schema::BASE_CONTENT_REVISION_KEY;
use crate::StoreError;

impl LayeredStore {
    pub(super) fn layer_transaction_written<T>(
        &self,
        work: impl FnOnce(&dyn RowStore) -> Result<T, StoreError>,
    ) -> Result<(T, WrittenKeys), StoreError> {
        if self.base.layer_depth() > 0 {
            return self.overlay.write_transaction_settled(
                |rows| {
                    let recording = RecordingRows::new(rows, false);
                    Ok((work(&recording)?, recording.take_written()))
                },
                |rows, _, _| clear_hidden_totals(rows),
            );
        }
        let (value, _, _) = self.overlay.write_transaction_settled(
            |rows| {
                let pin = read_counter(rows, BASE_CONTENT_REVISION_KEY)?;
                let content = self.overlay.content_revision()?;
                let stored = read_hidden_totals(rows)?.filter(|(base, revision, _)| {
                    pin == Some(*base) && content == *revision && pin == self.base.content_revision().ok()
                });
                let recording = RecordingRows::new(rows, stored.is_some());
                let value = work(&recording)?;
                Ok(((value, recording.take_written()), stored, recording.finish()))
            },
            |rows, (_, stored, region), content| {
                let Some(pin) = read_counter(rows, BASE_CONTENT_REVISION_KEY)?
                    .filter(|pin| Some(*pin) == self.base.content_revision().ok()) else {
                    return clear_hidden_totals(rows);
                };
                let totals = match stored {
                    Some((before, _, prior)) if *before == pin && !region.gave_up => {
                        let mut totals = prior.clone();
                        totals.add(&hidden_totals_delta(&self.overlay, &*self.base, region)?);
                        totals
                    }
                    _ => self.full_hidden_totals()?,
                };
                write_hidden_totals(rows, pin, content, &totals)
            },
        )?;
        Ok(value)
    }
}
