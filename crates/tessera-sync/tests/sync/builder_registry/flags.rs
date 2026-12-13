use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_reregister_preserves_set_bits_and_registration_time", move || {
        let tree = temp_tree("registry-reregister");
        let first = pin_project(&tree.root, &tree.root).unwrap();
        let again = register_project(&tree.root, &tree.root, &RegisterOptions::default()).unwrap();
        assert_eq!(again.flags, 1);
        assert_eq!(again.registered_at, first.registered_at);
        let seeded = register_project(&tree.root, &tree.root, &RegisterOptions {
            seeded: true, ..Default::default()
        }).unwrap();
        assert_eq!(seeded.flags, 3);
        let again = register_project(&tree.root, &tree.root, &RegisterOptions::default()).unwrap();
        assert_eq!(again.flags, 3);
        assert_eq!(again.registered_at, first.registered_at);
        assert_eq!(unpin_project(&tree.root, &tree.root).unwrap().unwrap().flags, 2);
        assert_eq!(list_registered_projects(&tree.root).len(), 1);
    });

    cases.check("zit_nonce_replacement_and_pin_unpin_preservation", move || {
        let tree = temp_tree("registry-nonce");
        let state = &tree.root;
        assert_eq!(register_project(state, state, &RegisterOptions::default()).unwrap().seed_nonce, None);
        let seeded = RegisterOptions { seeded: true, seed_nonce: Some("aaaa".into()), ..Default::default() };
        assert_eq!(register_project(state, state, &seeded).unwrap().seed_nonce.as_deref(), Some("aaaa"));
        let common = RegisterOptions { common_dir: Some("/some/common".into()), ..Default::default() };
        assert_eq!(register_project(state, state, &common).unwrap().seed_nonce.as_deref(), Some("aaaa"));
        let pinned = pin_project(state, state).unwrap();
        assert_eq!(pinned.flags, 3);
        assert_eq!(pinned.common_dir.as_deref(), Some("/some/common"));
        assert_eq!(pinned.seed_nonce.as_deref(), Some("aaaa"));
        let unpinned = unpin_project(state, state).unwrap().unwrap();
        assert_eq!(unpinned.flags, 2);
        assert_eq!(unpinned.common_dir.as_deref(), Some("/some/common"));
        assert_eq!(unpinned.seed_nonce.as_deref(), Some("aaaa"));
        assert_eq!(unpinned.registered_at, pinned.registered_at);
        let replacement = RegisterOptions { seeded: true, seed_nonce: Some("bbbb".into()), ..Default::default() };
        assert_eq!(register_project(state, state, &replacement).unwrap().seed_nonce.as_deref(), Some("bbbb"));
        assert_eq!(registered_project_of(state, state).unwrap().seed_nonce.as_deref(), Some("bbbb"));
    });

    #[cfg(unix)]
    cases.check("zit_symlink_and_canonical_spelling_share_one_record", move || {
        let tree = temp_tree("registry-symlink");
        let root = tree.root.join("project");
        let link = tree.root.join("alias");
        fs::create_dir(&root).unwrap();
        std::os::unix::fs::symlink(&root, &link).unwrap();
        let pinned = pin_project(&tree.root, &link).unwrap();
        assert_eq!(pinned.root, root_string(&root));
        assert_eq!(pinned.flags, 1);
        assert_eq!(registered_project_of(&tree.root, &root), Some(pinned));
        assert_eq!(unpin_project(&tree.root, &link).unwrap().unwrap().flags, 0);
        assert_eq!(registered_project_of(&tree.root, &root).unwrap().flags, 0);
        assert_eq!(list_registered_projects(&tree.root).len(), 1);
        assert!(unregister_project(&tree.root, &link).unwrap());
        assert_eq!(registered_project_of(&tree.root, &root), None);
        assert!(root.is_dir());
    });
}
