//! `OrphansStoreOver`: the queries `find_orphans` makes, over the index's read traits (fork store.ts `storeOn`). Its
//! constructor is `orphans_store_over`; the queries are in `orphans_store_over_orphans_store`.

/// `OrphansStore` over borrowed node, edge and reference reads. It owns nothing: dropping it leaves the reads open.
pub struct OrphansStoreOver<'a, R: ?Sized> {
    pub(super) reads: &'a R,
    pub(super) reference_tail: fn(&str, Option<&str>) -> String,
}
