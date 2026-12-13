use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_freshness_u1b_cancelled_whole_tree_heal_is_incomplete", move || {
        let tree = temp_tree("freshness-cancel-heal");
        let root = tree.root.join("repo");
        project(&root);
        let store = build(&root, &tree.root.join("index.db"));
        wipe(&store, "main.py");
        assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
        let cancel = AtomicBool::new(true);
        let result = sync_repo(&root, &store, &options(), &mut NoSearchSink, &mut |_| {}, Some(&cancel)).unwrap();
        assert!(result.cancelled, "{result:?}");
        assert!(store.file_by_path("main.py").unwrap().is_none());
        assert_eq!(store.completion().unwrap(), IndexCompletion::Incomplete);
    });

    cases.check("rit_a_wiped_row_and_an_edit_sync_to_what_a_cold_build_of_the_final_tree_stores", move || {
        let tree = temp_tree("sync-heal");
        let root = tree.root.join("repo");
        project(&root);
        let store = build(&root, &tree.root.join("index.db"));
        wipe(&store, "main.py");
        write(&root, "extra.py", "from util import other, helper\n\n\ndef go():\n    return other()\n\n\ndef again():\n    return helper()\n");
        let result = sync_repo(&root, &store, &options(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(result.success && result.warnings.is_empty(), "{result:?}");

        let cold = build(&root, &tree.root.join("cold.db"));
        assert_eq!(snapshot(&store), snapshot(&cold));
        assert_eq!(result.added, ["main.py"], "the healed row's file is new to the sync");
        assert_eq!(result.modified, ["extra.py"]);
        assert_eq!(result.unchanged, 1);
    });

    cases.check("zit_sync_paths_vocab_heal_under_mark", move || {
        use IndexCompletion::{Complete, Incomplete};
        vocab_heal_cases(true, &[
            ("named-empty-owned", true, false, false, false, Some(1), false, Complete),
            ("named-empty-cancelled", true, false, false, true, None, false, Incomplete),
            ("named-filled-owned", false, false, false, false, Some(0), false, Complete),
            ("named-no-segmentable-names", true, true, false, false, Some(0), true, Complete),
            ("named-empty-job-step", true, false, true, false, Some(0), false, Complete),
        ]);
    });

    cases.check("zit_sync_repo_vocab_heal_under_mark", move || {
        use IndexCompletion::Complete;
        vocab_heal_cases(false, &[
            ("whole-empty-owned", true, false, false, false, Some(1), false, Complete),
            ("whole-filled-owned", false, false, false, false, Some(0), false, Complete),
            ("whole-empty-job-step", true, false, true, false, Some(0), false, Complete),
        ]);
    });
}
