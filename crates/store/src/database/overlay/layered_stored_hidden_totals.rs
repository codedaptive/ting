use super::hidden_stamp::HiddenStamp;
use super::hidden_totals::HiddenTotals;
use super::layered_store::LayeredStore;
use super::read_hidden_totals::read_hidden_totals;
use crate::StoreError;

impl LayeredStore {
    pub(super) fn stored_hidden_totals(&self) -> Result<Option<HiddenTotals>, StoreError> {
        self.require_current_pin()?;
        let Some((stamp, totals)) = read_hidden_totals(self.overlay.rows().as_ref())? else {
            return Ok(None);
        };
        let current = HiddenStamp {
            content: self.overlay.content_revision()?,
            chain: self.base.content_chain()?,
        };
        Ok((stamp == current).then_some(totals))
    }
}
