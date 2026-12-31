// codechi:test rit
use super::builder_client_test_support::{progressed, progressing};
use ::builder::BuildAnswer;

mod integration {
    use super::*;

    // The callback gets request 1's reports in order (not request 9's), and the answer is the reply's.
    #[test]
    fn index_in_with_progress_hands_over_its_rebuilds_progress() {
        let client = progressing(
            "index",
            r#"{"id":1,"ok":true,"result":{"success":true,"cancelled":false,"filesDiscovered":2,"filesIndexed":2,"filesUnsupported":0,"filesSkipped":0,"filesErrored":0,"nodesCreated":3,"edgesCreated":1,"referencesStored":0,"errors":[],"resolutionError":null,"totalMs":40.0,"warnings":[]}}"#,
        );
        let mut handed = Vec::new();
        let answer = client.index_in_with_progress("/x/r", None, false, &mut |report| handed.push(report.clone()));
        let build = BuildAnswer {
            success: true,
            cancelled: false,
            files_discovered: 2,
            files_indexed: 2,
            files_unsupported: 0,
            files_skipped: 0,
            files_errored: 0,
            nodes_created: 3,
            edges_created: 1,
            references_stored: 0,
            errors: Vec::new(),
            resolution_error: None,
            total_ms: 40.0,
            warnings: Vec::new(),
        };
        assert_eq!(answer, Ok(build));
        assert_eq!(handed, progressed());
    }
}
