use super::hidden_totals::HiddenTotals;
use super::layered_store::LayeredStore;
use super::read_hidden_totals::read_hidden_totals;
use crate::StoreError;

impl LayeredStore {
    pub(super) fn stored_hidden_totals(&self) -> Result<Option<HiddenTotals>, StoreError> {
        self.require_current_pin()?;
        if self.base.layer_depth() > 0 {
            return Ok(None);
        }
        let Some((pin, content, totals)) = read_hidden_totals(self.overlay.rows().as_ref())? else {
            return Ok(None);
        };
        Ok((Some(pin) == self.base_pin()? && content == self.overlay.content_revision()?).then_some(totals))
    }
}
