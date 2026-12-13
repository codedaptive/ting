use super::*;

#[test]
fn recovery_renderer_footers_appear_only_under_their_conditions() {
    let mut salvage_only = indexed(2);
    salvage_only.errors = salvaged(&["src/s.py"]);
    let body = concat!(
        "[OK] Indexed 2 files\n",
        "[i] 0 nodes, 0 edges in 0ms\n",
        "[!] 1 file(s) indexed from comment-stripped source after repeated parse failures - symbols may be incomplete (src/s.py)\n");
    assert_eq!(text(&salvage_only, true), format!("{body}[i] See .ccting/errors.log for details\n"));
    assert_eq!(text(&salvage_only, false), body);

    let mut all_failed = result(); all_failed.files_errored = 1;
    all_failed.errors = vec![entry(Some("read_error"), Severity::Error, "read", Some("src/a.py"))];
    assert_eq!(text(&all_failed, true), concat!(
        "[ERR] Indexing failed - all 1 files had errors\n",
        "Error breakdown\n",
        "1 files could not be read\n",
        "[i] See .ccting/errors.log for details\n"));

    let mut both = indexed(1); both.files_errored = 1;
    both.errors = vec![entry(Some("read_error"), Severity::Error, "read", Some("src/a.py")),
        entry(Some("salvaged_stripped"), Severity::Warning, "salvaged", Some("src/s.py"))];
    let footer = text(&both, true);
    assert_eq!(footer.matches("See .ccting/errors.log").count(), 1, "{footer}");
    assert_eq!(footer, concat!(
        "[OK] Indexed 1 files (1 could not be parsed)\n",
        "[i] 0 nodes, 0 edges in 0ms\n",
        "[!] 1 file(s) indexed from comment-stripped source after repeated parse failures - symbols may be incomplete (src/s.py)\n",
        "Error breakdown\n",
        "1 files could not be read\n",
        "[i] See .ccting/errors.log for details\n",
        "[i] The index is fully usable - only the failed files are missing.\n"));
}

#[test]
fn recovery_renderer_every_write_failure_is_returned_to_the_caller() {
    let mut early = result(); early.success = false;
    early.errors = vec![entry(Some("writer_lock"), Severity::Error, "another writer", None)];
    let mut all_failed = result(); all_failed.files_errored = 1;
    all_failed.errors = vec![entry(Some("read_error"), Severity::Error, "read", Some("src/a.py"))];
    let mut unsupported = result(); unsupported.files_unsupported = 3;
    for r in [early, all_failed, mixed(), unsupported] {
        let mut counted = Refusing { writes: 0, from: usize::MAX };
        print_index_result(&r, true, cli_index_progress::LogStyle::Plain, &ASCII_GLYPHS, &mut counted).unwrap();
        let total = counted.writes;
        assert!(total > 0);
        for from in 0..total {
            let mut sink = Refusing { writes: 0, from };
            assert!(print_index_result(&r, true, cli_index_progress::LogStyle::Plain, &ASCII_GLYPHS, &mut sink).is_err(),
                "a refused write at {from} of {total} was swallowed");
        }
    }
}
