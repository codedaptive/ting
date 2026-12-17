// codechi:test rit
use super::builder_client_test_support::{assert_sends_folder, progressed, progressing};
use ::builder::{BuildAnswer, InitAnswer};

mod integration {
    use super::*;

    // The callback gets request 1's reports in order (not request 9's), and the answer is the reply's.
    #[test]
    fn init_in_with_progress_hands_over_its_builds_progress() {
        let client = progressing(
            "init",
            r#"{"id":1,"ok":true,"result":{"outcome":"built","build":{"success":true,"cancelled":false,"filesDiscovered":2,"filesIndexed":2,"filesUnsupported":0,"filesSkipped":0,"filesErrored":0,"nodesCreated":3,"edgesCreated":1,"referencesStored":0,"errors":[],"resolutionError":null,"totalMs":40.0,"warnings":[]}}}"#,
        );
        let mut handed = Vec::new();
        let answer = client.init_in_with_progress("/x/r", None, &mut |report| handed.push(report.clone()));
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
        assert_eq!(answer, Ok(InitAnswer::Built { build, schemaless_rebuilt: false }));
        assert_eq!(handed, progressed());
    }

    #[test]
    fn init_in_with_progress_sends_its_folder() {
        assert_sends_folder(|client, folder| {
            let _ = client.init_in_with_progress("/x/r", folder, &mut |_| {});
        });
    }
}
