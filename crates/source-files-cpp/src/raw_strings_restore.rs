//! `RawStrings::restore`: the `restore` the fork's `maskCppRawStrings` returns.

use super::RawStrings;

impl RawStrings {
    /// Put the raw literals back into `blanked` (the masked source after the passes): each NUL unit inside a
    /// literal's span becomes the original unit again, so a blank that removed a whole annotation around a raw
    /// argument stays. A text the passes left as masked gives the original; so does one whose length changed, which
    /// can no longer be restored at the original offsets. With no raw literal, `blanked` is returned as it is.
    pub fn restore(&self, blanked: Vec<u16>) -> Vec<u16> {
        if self.spans.is_empty() {
            return blanked;
        }
        if blanked == self.masked || blanked.len() != self.original.len() {
            return self.original.clone();
        }
        let mut out = blanked;
        for &(start, end) in &self.spans {
            for i in start..end {
                if out[i] == 0 {
                    out[i] = self.original[i];
                }
            }
        }
        out
    }
}
