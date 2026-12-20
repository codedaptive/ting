// codechi:test zit
use super::check_removed_metadata::check_removed_metadata;
use crate::StoreError;

#[test]
fn removing_metadata_checks_keys() {
    let mut failures = Vec::new();
    for (case, metadata, removed, expected) in [
        ("base epoch", &[][..], &["base_content_epoch"][..], "reserved"),
        ("epoch", &[][..], &["content_epoch"][..], "reserved"),
        ("base pin", &[][..], &["base_content_revision"][..], "reserved"),
        ("write count", &[][..], &["write_count"][..], "reserved"),
        ("incomplete", &[][..], &["index_incomplete"][..], "reserved"),
        ("copied in", &[][..], &["copied_in"][..], "reserved"),
        ("layer kind", &[][..], &["layer_kind"][..], "reserved"),
        ("revision", &[][..], &["revision"][..], "reserved"),
        ("content revision", &[][..], &["content_revision"][..], "reserved"),
        ("search counts", &[][..], &["search_counts_pending"][..], "reserved"),
        ("indexed at commit", &[][..], &["indexed_at_commit"][..], "reserved"),
        ("overlap", &[("commit", "v")][..], &["commit"][..], "overlap"),
        ("ordinary", &[("commit", "v")][..], &["other"][..], "ok"),
        ("empty", &[("commit", "v")][..], &[][..], "ok"),
        ("reserved before overlap", &[("revision", "v")][..], &["revision"][..], "reserved"),
        ("reserved before earlier overlap", &[("commit", "v")][..], &["commit", "revision"][..], "reserved"),
    ] {
        let result = check_removed_metadata(metadata, removed);
        let valid = match (expected, result) {
            ("ok", Ok(())) => true,
            ("reserved", Err(StoreError::ReservedMetadataKey { key })) => key == match case {
                "base epoch" => "base_content_epoch",
                "epoch" => "content_epoch",
                "base pin" => "base_content_revision",
                "write count" => "write_count",
                "incomplete" => "index_incomplete",
                "copied in" => "copied_in",
                "layer kind" => "layer_kind",
                "content revision" => "content_revision",
                "search counts" => "search_counts_pending",
                "indexed at commit" => "indexed_at_commit",
                _ => "revision",
            },
            ("overlap", Err(StoreError::MetadataSetAndRemoved { key })) => key == "commit",
            _ => false,
        };
        if !valid { failures.push(case); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
