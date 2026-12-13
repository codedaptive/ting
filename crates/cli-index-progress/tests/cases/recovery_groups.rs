use super::*;

#[test]
fn recovery_renderer_early_failure_reports_the_first_error_and_only_then_falls_back() {
    let mut r = result(); r.success = false;
    r.errors = vec![entry(Some("parse_error"), Severity::Warning, "parse warn", Some("a.py")),
        entry(Some("writer_lock"), Severity::Error, "first error", None),
        entry(Some("other"), Severity::Error, "second error", None)];
    assert_eq!(text(&r, false), "[ERR] first error\n");
    r.files_errored = 1;
    assert_eq!(text(&r, false),
        "[ERR] Indexing failed - all 1 files had errors\nError breakdown\n1 writer_lock\n1 other\n");
    let mut partial = indexed(2); partial.success = false;
    partial.errors = vec![entry(Some("parse_error"), Severity::Warning, "parse warn", Some("a.py"))];
    assert_eq!(text(&partial, false),
        "[OK] Indexed 2 files\n[i] 0 nodes, 0 edges in 0ms\n[!] parse warn\n");
}

#[test]
fn recovery_renderer_warning_groups_keep_fixed_order_whatever_the_input_order() {
    let mut r = indexed(1);
    r.errors = vec![entry(Some("salvaged_stripped"), Severity::Warning, "salvaged", Some("src/s1.py")),
        entry(Some("index_partial"), Severity::Warning, "partial", None),
        entry(Some("parse_error"), Severity::Warning, "parse", Some("src/p.py"))];
    assert_eq!(text(&r, false), concat!(
        "[OK] Indexed 1 files\n",
        "[i] 0 nodes, 0 edges in 0ms\n",
        "[!] parse\n",
        "[!] partial\n",
        "[!] 1 file(s) indexed from comment-stripped source after repeated parse failures - symbols may be incomplete (src/s1.py)\n"));
}

#[test]
fn recovery_renderer_salvage_samples_three_files_then_ellipsis() {
    let mut five = indexed(5);
    five.errors = salvaged(&["p1.py", "p2.py", "p3.py", "p4.py", "p5.py"]);
    assert_eq!(text(&five, false), concat!(
        "[OK] Indexed 5 files\n",
        "[i] 0 nodes, 0 edges in 0ms\n",
        "[!] 5 file(s) indexed from comment-stripped source after repeated parse failures - symbols may be incomplete (p1.py, p2.py, p3.py, ...)\n"));
    let mut three = indexed(3);
    three.errors = salvaged(&["p1.py", "p2.py", "p3.py"]);
    assert_eq!(text(&three, false), concat!(
        "[OK] Indexed 3 files\n",
        "[i] 0 nodes, 0 edges in 0ms\n",
        "[!] 3 file(s) indexed from comment-stripped source after repeated parse failures - symbols may be incomplete (p1.py, p2.py, p3.py)\n"));
}

#[test]
fn recovery_renderer_error_breakdown_is_first_seen_and_counts_only_errors() {
    let mut r = indexed(1); r.files_errored = 7;
    r.errors = vec![
        entry(Some("read_error"), Severity::Error, "e1", Some("a.py")),
        entry(Some("path_traversal"), Severity::Error, "e2", Some("b.py")),
        entry(Some("parse_error"), Severity::Warning, "parse warning", Some("c.py")),
        entry(Some("read_error"), Severity::Error, "e4", Some("d.py")),
        entry(None, Severity::Error, "e5", Some("e.py")),
        entry(Some(""), Severity::Error, "e6", Some("f.py")),
        entry(Some("size_exceeded"), Severity::Error, "e7", Some("g.py")),
        entry(Some("custom_code"), Severity::Error, "e8", Some("h.py")),
        entry(Some("unsupported_language"), Severity::Error, "e9", Some("i.py")),
        entry(Some("parser_error"), Severity::Error, "e10", Some("j.py")),
        entry(Some("path_traversal"), Severity::Error, "e11", Some("k.py")),
    ];
    assert_eq!(text(&r, false), concat!(
        "[OK] Indexed 1 files (7 could not be parsed)\n",
        "[i] 0 nodes, 0 edges in 0ms\n",
        "[!] parse warning\n",
        "Error breakdown\n",
        "2 files could not be read\n",
        "2 blocked paths\n",
        "2 unknown\n",
        "1 files exceeded size limit\n",
        "1 custom_code\n",
        "1 unsupported language\n",
        "1 parser initialization failures\n",
        "[i] The index is fully usable - only the failed files are missing.\n"));
}
