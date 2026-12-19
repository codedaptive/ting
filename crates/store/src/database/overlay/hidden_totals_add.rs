use super::hidden_totals::HiddenTotals;

impl HiddenTotals {
    pub(super) fn add(&mut self, other: &Self) {
        self.combine(other, 1);
    }
}
