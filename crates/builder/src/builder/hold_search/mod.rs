//! A builder hold's search writer taken for a sync job before its first write (`take_hold_search`) and returned with
//! its generation check (`put_back_search`).
//! Also holds the builder-side tests of index's open and compact helpers, which import them from `index`.

mod put_back_search;
pub(super) use put_back_search::put_back_search;
mod take_hold_search;
pub(super) use take_hold_search::take_hold_search;
