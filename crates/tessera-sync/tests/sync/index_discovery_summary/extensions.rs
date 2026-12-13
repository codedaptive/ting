use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("rit_unsupported_summary_reports_accepted_scanning_files_before_parsing", move || {
        let tree = temp_tree("unsupported-summary-progress");
        let root = tree.root.join("repo");
        mixed_tree(&root);
        let db = tree.root.join("index.db");
        let mut events: Vec<(IndexProgress, ThreadId)> = Vec::new();
        let result = build_project_index(
            &root,
            &db,
            &IndexOptions::default(),
            Duration::ZERO,
            &mut |p: &IndexProgress| events.push((p.clone(), std::thread::current().id())),
            None,
        )
        .unwrap();
        assert!(result.success && result.warnings.is_empty(), "{result:?}");

        let caller = std::thread::current().id();
        assert!(events.iter().all(|(_, thread)| *thread == caller), "every report comes from the calling thread");
        assert_eq!(
            events[0].0,
            IndexProgress {
                phase: IndexPhase::Scanning,
                current: 0,
                total: 0,
                current_file: None,
            },
            "the initial scanning report stays"
        );

        let accepted = scan_directory(&root, &ScanConfig::default());
        assert_eq!(accepted.len(), 3, "the three supported files are the accepted ones: {accepted:?}");
        let per_file: Vec<(usize, usize, Option<String>)> = events
            .iter()
            .map(|(p, _)| p)
            .filter(|p| p.phase == IndexPhase::Scanning && p.current > 0)
            .map(|p| (p.current, p.total, p.current_file.clone()))
            .collect();
        let expected: Vec<(usize, usize, Option<String>)> = accepted
            .iter()
            .enumerate()
            .map(|(i, path)| (i + 1, 0, Some(path.clone())))
            .collect();
        assert_eq!(per_file, expected, "one scanning report per accepted file, in discovery order, total unknown");

        let last_scanning = events.iter().rposition(|(p, _)| p.phase == IndexPhase::Scanning);
        let first_parsing = events.iter().position(|(p, _)| p.phase == IndexPhase::Parsing);
        assert!(last_scanning < first_parsing, "every scanning report comes before parsing begins");

        assert_eq!(result.files_discovered, 3);
        assert_eq!(result.files_skipped_unsupported, Some(4), "{result:?}");
        assert_eq!(result.top_unsupported_extensions, Some(mixed_top()));
    });

    cases.check("rit_unsupported_summary_ranks_the_top_five_and_sums_every_extension", move || {
        let tree = temp_tree("unsupported-summary-rank");
        let root = tree.root.join("repo");
        write(&root, "src/lib.rs", "pub fn lib() {}\n");
        for n in 1..=5 {
            write(&root, &format!("logs/{n}.log"), "x\n");
        }
        write(&root, "docs/a.txt", "x\n");
        write(&root, "docs/b.txt", "x\n");
        write(&root, "docs/c.txt", "x\n");
        write(&root, "docs/NOTES.TXT", "x\n");
        for name in ["x.a_b", "y.a_b", "x.a-b", "y.a-b"] {
            write(&root, &format!("odd/{name}"), "x\n");
        }
        write(&root, "old.bak", "x\n");
        write(&root, "data.csv", "x\n");
        write(&root, "tmp.zz", "x\n");
        let db = tree.root.join("index.db");
        let result = build(&root, &db, &IndexOptions::default());
        assert_eq!(result.files_skipped_unsupported, Some(16), "every extension counts, not only the top five");
        assert_eq!(
            result.top_unsupported_extensions,
            Some(vec![entry(".log", 5), entry(".txt", 4), entry(".a_b", 2), entry(".a-b", 2), entry(".bak", 1)]),
            "by count, then locale order: `_` sorts before `-`, where byte order would put `-` first"
        );
    });

    cases.check("rit_unsupported_summary_leaves_out_excluded_and_ignored_files_and_lowercases_suffixes", move || {
        let tree = temp_tree("unsupported-summary-config");
        let root = tree.root.join("repo");
        write(&root, ".gitignore", "ignored/\n*.tmp\n");
        write(&root, "src/a.rs", "pub fn a() {}\n");
        write(&root, "ignored/cache.log", "x\n");
        write(&root, "scratch.tmp", "x\n");
        write(&root, "generated/out.log", "x\n");
        write(&root, "VISIBLE.LOG", "x\n");
        write(&root, "Notes.MD", "x\n");
        let db = tree.root.join("index.db");
        let options = IndexOptions {
            scan: Some(ScanConfig { exclude: vec!["generated/".into()], ..ScanConfig::default() }),
            ..IndexOptions::default()
        };
        let result = build(&root, &db, &options);
        assert_eq!(result.files_skipped_unsupported, Some(2), "{result:?}");
        assert_eq!(result.top_unsupported_extensions, Some(vec![entry(".log", 1), entry(".md", 1)]));
    });

    cases.check("rit_unsupported_summary_is_absent_when_discovery_skipped_nothing", move || {
        let tree = temp_tree("unsupported-summary-none");
        let root = tree.root.join("repo");
        write(&root, "src/a.rs", "pub fn a() {}\n");
        write(&root, "src/b.rs", "pub fn b() {}\n");
        let db = tree.root.join("index.db");
        let result = build(&root, &db, &IndexOptions::default());
        assert!(result.success, "{result:?}");
        assert_eq!((result.files_skipped_unsupported, result.top_unsupported_extensions), (None, None));
    });

    cases.check("rit_unsupported_summary_reports_a_tree_with_only_unsupported_files", move || {
        let tree = temp_tree("unsupported-summary-only");
        let root = tree.root.join("repo");
        write(&root, "README.md", "# notes\n");
        write(&root, "data.csv", "a,b\n");
        let db = tree.root.join("index.db");
        let result = build(&root, &db, &IndexOptions::default());
        assert_eq!(result.files_discovered, 0);
        assert_eq!(result.files_skipped_unsupported, Some(2), "{result:?}");
        assert_eq!(result.top_unsupported_extensions, Some(vec![entry(".csv", 1), entry(".md", 1)]));
    });
}
