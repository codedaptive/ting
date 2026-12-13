use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("rit_unsupported_summary_walk_include_adds_a_file_without_a_scanning_report", move || {
        let tree = temp_tree("unsupported-summary-include");
        let root = tree.root.join("repo");
        write(&root, ".gitignore", "gen/\n");
        write(&root, "src/a.rs", "pub fn a() {}\n");
        write(&root, "gen/b.rs", "pub fn b() {}\n");
        let db = tree.root.join("index.db");
        let options = IndexOptions {
            scan: Some(ScanConfig { include: vec!["gen/".into()], ..ScanConfig::default() }),
            ..IndexOptions::default()
        };
        let mut scanning: Vec<IndexProgress> = Vec::new();
        let result = build_project_index(
            &root,
            &db,
            &options,
            Duration::ZERO,
            &mut |p: &IndexProgress| {
                if p.phase == IndexPhase::Scanning {
                    scanning.push(p.clone());
                }
            },
            None,
        )
        .unwrap();
        assert_eq!(result.files_discovered, 2, "{result:?}");
        let reported: Vec<Option<String>> =
            scanning.iter().filter(|p| p.current > 0).map(|p| p.current_file.clone()).collect();
        assert_eq!(reported, vec![Some("src/a.rs".to_string())], "the walk's final include union reports nothing");
        assert!(Store::open_reader(&db).unwrap().file_by_path("gen/b.rs").unwrap().is_some());
    });

    cases.check("rit_unsupported_summary_is_omitted_when_cancelled_before_the_first_file_is_found", move || {
        let trigger = |p: &IndexProgress| p.phase == IndexPhase::Scanning && p.current == 0;
        let (result, files) = cancelled_at("unsupported-summary-cancel-initial", trigger);
        assert!(result.cancelled && !result.success, "{result:?}");
        assert_eq!(result.files_indexed + result.files_errored, 1, "the file handed over is kept, no more");
        assert_eq!(files, 1);
        assert!(matches!(result.resolution, ResolutionOutcome::NotRun { .. }), "{:?}", result.resolution);
        assert_eq!((result.files_skipped_unsupported, result.top_unsupported_extensions), (None, None));
    });

    cases.check("rit_unsupported_summary_is_omitted_when_cancelled_while_scanning", move || {
        let trigger = |p: &IndexProgress| p.phase == IndexPhase::Scanning && p.current == 1;
        let (result, files) = cancelled_at("unsupported-summary-cancel-scan", trigger);
        assert!(result.cancelled && !result.success, "{result:?}");
        assert_eq!(result.files_indexed + result.files_errored, 1, "the file handed over is kept, no more");
        assert_eq!(files, 1);
        assert!(matches!(result.resolution, ResolutionOutcome::NotRun { .. }), "{:?}", result.resolution);
        assert_eq!((result.files_skipped_unsupported, result.top_unsupported_extensions), (None, None));
    });

    cases.check("rit_unsupported_summary_is_kept_when_cancelled_while_parsing", move || {
        let trigger = |p: &IndexProgress| p.phase == IndexPhase::Parsing;
        let (result, files) = cancelled_at("unsupported-summary-cancel-parse", trigger);
        assert!(result.cancelled && !result.success, "{result:?}");
        assert_eq!(result.files_indexed + result.files_errored, 1, "the file handed over is kept, no more");
        assert_eq!(files, 1);
        assert!(matches!(result.resolution, ResolutionOutcome::NotRun { .. }), "{:?}", result.resolution);
        assert_eq!(result.files_skipped_unsupported, Some(4));
        assert_eq!(result.top_unsupported_extensions, Some(mixed_top()));
    });

    cases.check("rit_unsupported_summary_sync_reextraction_reports_no_summary", move || {
        let tree = temp_tree("unsupported-summary-sync");
        let root = tree.root.join("repo");
        mixed_tree(&root);
        let db = tree.root.join("index.db");
        let built = build(&root, &db, &IndexOptions::default());
        assert_eq!(built.files_skipped_unsupported, Some(4));
        write(&root, "src/b.rs", "pub fn b() { }\n");
        let synced = sync_project_index(&root, &db, &IndexOptions::default(), Duration::ZERO, &mut |_| {}, None).unwrap();
        assert!(synced.success, "{synced:?}");
        assert_eq!(synced.modified, ["src/b.rs"], "{synced:?}");
        assert_eq!(
            (synced.extraction.files_skipped_unsupported, synced.extraction.top_unsupported_extensions),
            (None, None),
            "a sync's re-extraction does no discovery, so it carries no summary"
        );
    });
}
