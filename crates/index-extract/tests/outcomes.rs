use extract_base_control::KernelError;
use index_extract::{count_bundle, extract_one, timed_out_bundle, FileOutcome};
use shared_model::{ExtractionResult, Language, Severity, UnresolvedReference};
use source_memory::MemorySource;
use std::{path::Path, time::Duration};

#[test]
fn source_rows() {
    let mut source = MemorySource::default();
    let root = Path::new("/repo");
    source.insert(root.join("a.rs"), "text", 9);
    let file = extract_one(&source, root, "a.rs", &Default::default(), 15, |_, _, _| Default::default(), |path, text, language| {
        assert_eq!((path, text, language), ("a.rs", "text", Language::Rust));
        Ok(ExtractionResult { unresolved_references: vec![UnresolvedReference::default()], ..Default::default() })
    });
    let row = file.record.as_ref().unwrap();
    assert_eq!((row.path.as_str(), row.size, row.modified_at, row.indexed_at), ("a.rs", 4, 9, 15));
    assert_eq!(row.content_hash, source_model::hash_content("text"));
    assert_eq!(file.references[0].file_path.as_deref(), Some("a.rs"));
    assert_eq!(file.references[0].language, Some(Language::Rust));
    let mut result = index_data::IndexResult::<()>::new(1, 0.0);
    count_bundle(&mut result, &file);
    assert_eq!(result.files_skipped, 1);
}

#[test]
fn errors() {
    use KernelError::*;
    let mut source = MemorySource::default();
    let root = Path::new("/repo");
    source.insert(root.join("a.rs"), "text", 9);
    for (error, code, outcome) in [
        (Defer("later".into()), "kernel_defer", FileOutcome::Deferred),
        (Unsupported(Language::Rust), "unsupported_language", FileOutcome::Unsupported),
        (NotMarkup(Language::Rust), "no_extractor", FileOutcome::Unsupported),
        (Failed("parse".into()), "parse_error", FileOutcome::Failed),
        (Decode("row".into()), "kernel_decode", FileOutcome::Failed),
        (Cancelled, "kernel_cancelled", FileOutcome::Failed),
    ] {
        let file = extract_one(&source, root, "a.rs", &Default::default(), 7, |_, _, _| panic!(), |_, _, _| Err(error));
        assert_eq!(file.outcome, outcome);
        assert_eq!(file.errors[0].code.as_deref(), Some(code));
        assert_eq!(file.errors[0].severity == Severity::Warning, outcome == FileOutcome::Unsupported);
        assert_eq!(file.record.unwrap().errors.unwrap(), file.errors);
    }
    let timeout = |path| timed_out_bundle(&source, root, path, &Default::default(), 7, Duration::from_micros(3999));
    assert_eq!(timeout("a.rs").errors[0].message, "Parse timed out after 3ms");
    assert!(timeout("gone.rs").record.is_none());
}

#[test]
fn limits() {
    let root = Path::new("/repo");
    let mut source = MemorySource::default();
    let size = source_data::MAX_SOURCE_FILE_SIZE_BYTES as usize + 1;
    source.insert(root.join("big.rs"), vec![0; size], 1);
    let mut packet = vec![0u8; 188];
    packet[0] = 0x47;
    source.insert(root.join("clip.ts"), packet.repeat(20), 2);
    let one = |path| extract_one(&source, root, path, &Default::default(), 1, |_, _, _| panic!(), |_, _, _| panic!());
    let missing = one("gone.rs");
    assert_eq!(missing.outcome, FileOutcome::ReadError);
    assert!(missing.record.is_none());
    assert_eq!(missing.errors[0].code.as_deref(), Some("read_error"));
    let big = one("big.rs");
    assert_eq!(big.outcome, FileOutcome::Oversize);
    assert_eq!(big.record.unwrap().size, size as u64);
    assert_eq!(big.errors[0].code.as_deref(), Some("size_exceeded"));
    let video = one("clip.ts");
    assert_eq!(video.outcome, FileOutcome::Skipped);
    assert!(video.record.is_none() && video.errors.is_empty());
}
