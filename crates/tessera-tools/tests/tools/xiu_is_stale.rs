use ::shared::test_support::TempDir;
use ::shared_model::{FileRecord, Language};
use ::source_model::hash_content;
use ::source_model::indexed_hash_input;
use ::source_files_limits::stat_of;
use ::source_data::MAX_SOURCE_FILE_SIZE_BYTES;
use ::tool_support_revision::is_stale;

struct StaleCase {
    bytes: &'static [u8],
    has_record: bool,
    path_kind: &'static str,
    size_delta: u64,
    mtime_delta: i64,
    matching_hash: bool,
    oversize: bool,
    expected: bool,
}

fn stale_case(name: &str, case: StaleCase) {
    let dir = TempDir::new("xiu-is-stale");
    let path = dir.join("indexed");
    std::fs::write(&path, case.bytes).unwrap();
    if case.oversize {
        std::fs::OpenOptions::new()
            .write(true)
            .open(&path)
            .unwrap()
            .set_len(MAX_SOURCE_FILE_SIZE_BYTES + 1)
            .unwrap();
    }
    let metadata = std::fs::metadata(&path).unwrap();
    let stat = stat_of(&metadata, metadata.len());
    let indexed_text = indexed_hash_input(stat.size, || {
        String::from_utf8_lossy(case.bytes).into_owned()
    });
    let record = FileRecord {
        path: name.into(),
        content_hash: hash_content(if case.matching_hash {
            &indexed_text
        } else {
            "different indexed text"
        }),
        language: Language::Rust,
        size: stat.size + case.size_delta,
        modified_at: stat.modified_at + case.mtime_delta,
        indexed_at: 0,
        node_count: 0,
        errors: None,
        generated: Some(false),
    };
    let path = match case.path_kind {
        "gone" => dir.join("absent"),
        "not-directory" => path.join("child"),
        "dangling" => {
            let link = dir.join("link");
            std::os::unix::fs::symlink(dir.join("absent"), &link).unwrap();
            link
        }
        _ => path,
    };
    assert_eq!(
        is_stale(&source_files::DiskSource, case.has_record.then_some(&record), &path),
        case.expected,
        "{name}"
    );
}

/// Compare each on-disk state with its recorded metadata and hash.
pub(crate) fn cases(cases: &mut crate::Cases) {
    for (name, input) in [
        ("zit_is_stale_unindexed", StaleCase { bytes: b"abc", has_record: false, path_kind: "file", size_delta: 0, mtime_delta: 0, matching_hash: true, oversize: false, expected: true }),
        ("zit_is_stale_record_present_path_gone", StaleCase { bytes: b"abc", has_record: true, path_kind: "gone", size_delta: 0, mtime_delta: 0, matching_hash: true, oversize: false, expected: true }),
        ("zit_is_stale_folder_turned_into_file", StaleCase { bytes: b"abc", has_record: true, path_kind: "not-directory", size_delta: 0, mtime_delta: 0, matching_hash: true, oversize: false, expected: true }),
        ("zit_is_stale_dangling_symlink", StaleCase { bytes: b"abc", has_record: true, path_kind: "dangling", size_delta: 0, mtime_delta: 0, matching_hash: true, oversize: false, expected: false }),
        ("zit_is_stale_equal_stat_and_hash", StaleCase { bytes: b"abc", has_record: true, path_kind: "file", size_delta: 0, mtime_delta: 0, matching_hash: true, oversize: false, expected: false }),
        ("zit_is_stale_equal_stat_different_hash", StaleCase { bytes: b"abc", has_record: true, path_kind: "file", size_delta: 0, mtime_delta: 0, matching_hash: false, oversize: false, expected: true }),
        ("zit_is_stale_size_diff_same_content", StaleCase { bytes: b"abc", has_record: true, path_kind: "file", size_delta: 1, mtime_delta: 0, matching_hash: true, oversize: false, expected: false }),
        ("zit_is_stale_size_diff_changed_content", StaleCase { bytes: b"abc", has_record: true, path_kind: "file", size_delta: 1, mtime_delta: 0, matching_hash: false, oversize: false, expected: true }),
        ("zit_is_stale_mtime_diff_same_content", StaleCase { bytes: b"abc", has_record: true, path_kind: "file", size_delta: 0, mtime_delta: 1, matching_hash: true, oversize: false, expected: false }),
        ("zit_is_stale_mtime_diff_changed_content", StaleCase { bytes: b"abc", has_record: true, path_kind: "file", size_delta: 0, mtime_delta: 1, matching_hash: false, oversize: false, expected: true }),
        ("zit_is_stale_lossy_indexed_content", StaleCase { bytes: &[0xff, 0xfe, b'a'], has_record: true, path_kind: "file", size_delta: 0, mtime_delta: 1, matching_hash: true, oversize: false, expected: false }),
        ("zit_is_stale_lossy_indexed_changed", StaleCase { bytes: &[0xff, 0xfe, b'a'], has_record: true, path_kind: "file", size_delta: 0, mtime_delta: 1, matching_hash: false, oversize: false, expected: true }),
        ("zit_is_stale_oversize_indexed_stamp", StaleCase { bytes: b"abc", has_record: true, path_kind: "file", size_delta: 0, mtime_delta: 1, matching_hash: true, oversize: true, expected: false }),
    ] {
        cases.check(name, move || stale_case(name, input));
    }
}
