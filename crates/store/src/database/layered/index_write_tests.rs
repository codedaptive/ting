// codechi:test zit
use std::collections::BTreeSet;

use ::shared::{Edge, Language, UnresolvedReference};
use crate::layer_file::OverrideCause;
use crate::{
    BatchReport, EdgeKey, EdgeWrites, FileWrites, HideCauses, IndexRead, IndexWrite, MetadataWrites,
    ReferenceKey, ReferenceWrites, ReplaceReport, Store, StoreBatch, StoreError,
    SynthesisReplaceReport, SynthesisWrites,
};

#[test]
fn store_implements_all_write_traits() {
    fn file<S: FileWrites + ?Sized>() {}
    fn edge<S: EdgeWrites + ?Sized>() {}
    fn reference<S: ReferenceWrites + ?Sized>() {}
    fn metadata<S: MetadataWrites + ?Sized>() {}
    fn synthesis<S: SynthesisWrites + ?Sized>() {}
    fn index<S: IndexWrite + ?Sized>() {}

    file::<Store>();
    edge::<Store>();
    reference::<Store>();
    metadata::<Store>();
    synthesis::<Store>();
    index::<Store>();
}

#[test]
fn write_traits_are_object_safe_and_store_coerces_to_them() {
    let _: fn(&Store) -> &dyn FileWrites = |store| store;
    let _: fn(&Store) -> &dyn EdgeWrites = |store| store;
    let _: fn(&Store) -> &dyn ReferenceWrites = |store| store;
    let _: fn(&Store) -> &dyn MetadataWrites = |store| store;
    let _: fn(&Store) -> &dyn SynthesisWrites = |store| store;
    let _: fn(&Store) -> &dyn IndexWrite = |store| store;
}

#[test]
fn store_satisfies_sync_read_write_bound() {
    fn sync_bound<S: IndexRead + IndexWrite + ?Sized>() {}
    sync_bound::<Store>();
}

#[test]
fn write_method_signatures_match_the_contract() {
    let _: fn(&Store, &StoreBatch<'_>) -> Result<BatchReport, StoreError> =
        <Store as FileWrites>::write_batch;
    let _: fn(&Store, &[&str], &StoreBatch<'_>) -> Result<ReplaceReport, StoreError> =
        <Store as FileWrites>::replace_file_rows;
    let _: fn(&Store, &str) -> Result<usize, StoreError> =
        <Store as FileWrites>::delete_file_rows;
    let _: fn(&Store, &[EdgeKey], &HideCauses<EdgeKey>) -> Result<usize, StoreError> =
        <Store as EdgeWrites>::delete_edges_by_key;
    let _: fn(&Store) -> Result<i64, StoreError> = <Store as EdgeWrites>::max_edge_id;
    let _: fn(&Store, &[ReferenceKey], &HideCauses<ReferenceKey>) -> Result<usize, StoreError> =
        <Store as ReferenceWrites>::park_references_by_key;
    let _: fn(&Store, &[ReferenceKey], &HideCauses<ReferenceKey>) -> Result<usize, StoreError> =
        <Store as ReferenceWrites>::delete_references_by_key;
    let _: fn(&Store, Option<&[&str]>) -> Result<usize, StoreError> =
        <Store as ReferenceWrites>::requeue_parked_references;
    let _: fn(&Store, Language, Option<&[&str]>, &BTreeSet<OverrideCause>) -> Result<(usize, BTreeSet<String>), StoreError> =
        <Store as ReferenceWrites>::requeue_parked_references_by_language;
    let _: fn(&Store, &[&str], usize, usize) -> Result<usize, StoreError> =
        <Store as ReferenceWrites>::requeue_retryable_parked_references;
    let _: fn(&Store, &[EdgeKey], &[UnresolvedReference], &HideCauses<EdgeKey>) -> Result<usize, StoreError> =
        <Store as ReferenceWrites>::replace_edges_by_key_with_references;
    let _: fn(&Store, &str, &str, i64) -> Result<(), StoreError> =
        <Store as MetadataWrites>::set_metadata;
    let _: fn(&Store, &[Edge], &[&str]) -> Result<SynthesisReplaceReport, StoreError> =
        <Store as SynthesisWrites>::replace_synthesized_edges;
}
