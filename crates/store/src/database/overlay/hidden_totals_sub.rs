use super::hidden_totals::HiddenTotals;

impl HiddenTotals {
    pub(super) fn sub(&mut self, other: &Self) {
        self.combine(other, -1);
    }
}
