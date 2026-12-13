use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_s124_first_registration_writes_the_record", move || {
        let state = TempDir::new("registry-first-state");
        let root = TempDir::new("registry-first-root");
        let record = first_registration(&state, &root);
        let stored: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(record_path(&state, root.to_str().unwrap())).unwrap(),
        )
        .unwrap();
        assert_eq!(stored["root"], root.to_str().unwrap());
        assert_eq!(stored["flags"], 2);
        assert_eq!(stored["commonDir"], "/common/first");
        assert_eq!(stored["seedNonce"], "first-nonce");
        assert_eq!(stored["registeredAt"], record.registered_at);
        let timestamp = record.registered_at.as_bytes();
        assert_eq!(timestamp.len(), 24);
        for (index, byte) in timestamp.iter().enumerate() {
            match index {
                4 | 7 => assert_eq!(*byte, b'-'),
                10 => assert_eq!(*byte, b'T'),
                13 | 16 => assert_eq!(*byte, b':'),
                19 => assert_eq!(*byte, b'.'),
                23 => assert_eq!(*byte, b'Z'),
                _ => assert!(byte.is_ascii_digit()),
            }
        }
    });

    cases.check("zit_s124_empty_options_preserve_existing_registration", move || {
        let state = TempDir::new("registry-preserve-state");
        let root = TempDir::new("registry-preserve-root");
        let first = first_registration(&state, &root);
        let next = register_project(&state, &root, &RegisterOptions::default()).unwrap();
        assert_eq!(next.registered_at, first.registered_at);
        assert_eq!(next.flags, 2);
        assert_eq!(next.seed_nonce.as_deref(), Some("first-nonce"));
        assert_eq!(next.common_dir.as_deref(), Some("/common/first"));
    });

    cases.check("zit_s124_new_nonce_and_common_dir_replace_existing_values", move || {
        let state = TempDir::new("registry-replace-state");
        let root = TempDir::new("registry-replace-root");
        let first = first_registration(&state, &root);
        let next = register_project(&state, &root, &RegisterOptions {
            seeded: false,
            common_dir: Some("/common/second".into()),
            seed_nonce: Some("second-nonce".into()),
            ..RegisterOptions::default()
        }).unwrap();
        assert_eq!(next.registered_at, first.registered_at);
        assert_eq!(next.flags, 2);
        assert_eq!(next.common_dir.as_deref(), Some("/common/second"));
        assert_eq!(next.seed_nonce.as_deref(), Some("second-nonce"));
    });

    cases.check("zit_s124_registration_leaves_no_temporary_or_lock_files", move || {
        let state = TempDir::new("registry-clean-state");
        let root = TempDir::new("registry-clean-root");
        first_registration(&state, &root);
        register_project(&state, &root, &RegisterOptions::default()).unwrap();
        let entries: Vec<_> = std::fs::read_dir(state.join("projects"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        assert_eq!(entries, vec![record_path(&state, root.to_str().unwrap())]);
    });

    #[cfg(unix)]
    cases.check("zit_s124_registration_stores_canonical_root_through_symlink", move || {
        let state = TempDir::new("registry-symlink-state");
        let root = TempDir::new("registry-symlink-root");
        let link = state.join("root-link");
        std::os::unix::fs::symlink(&root, &link).unwrap();
        let record = first_registration(&state, &link);
        assert_eq!(record.root, root.to_str().unwrap());
        let stored: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(record_path(&state, root.to_str().unwrap())).unwrap(),
        ).unwrap();
        assert_eq!(stored["root"], root.to_str().unwrap());
    });
}
