//! `BlastStoreOver`: the blast walk's queries over the index's read traits (fork store.ts `storeOver`). Its
//! constructor is `store_over`; the queries are in `blast_store_over_blast_store`.

/// `BlastStore` over borrowed node and edge reads. It owns nothing: dropping it leaves the reads open.
pub struct BlastStoreOver<'a, R: ?Sized> {
    pub(super) reads: &'a R,
}
