use std::collections::HashMap;

use super::shadowed_reads::ShadowedReads;

impl ShadowedReads {
    pub(in crate::database) fn with_in_place(self, in_place: HashMap<i64, i64>) -> Self {
        let in_place_by_base = in_place.iter().map(|(&local, &base)| (base, local)).collect();
        let shadow = ShadowedReads { in_place, in_place_by_base, ..self };
        debug_assert_eq!(shadow.in_place.len(), shadow.in_place_by_base.len());
        shadow
    }
}
