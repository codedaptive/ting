use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_base_and_kind_round_trip", move || {
        let state = TempDir::new("registry-overlay-state");
        let root = TempDir::new("registry-overlay-root");
        let root_str = root.to_str().unwrap();
        let opts = RegisterOptions {
            base: Some("/a/base/path".into()),
            kind: Some(ProjectKind::Overlay),
            seed_nonce: Some("nonce".into()),
            ..RegisterOptions::default()
        };
        register_project(&state, &root, &opts).unwrap();
        let layer_file = layer_path(&state, root_str);
        let layer_json: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&layer_file).unwrap()).unwrap();
        assert_eq!(layer_json, serde_json::json!({
            "root": root_str, "kind": "overlay", "base": "/a/base/path"
        }));
        let layer = project_layer_of(&state, &root).unwrap();
        assert_eq!(layer.root, root_str);
        assert_eq!(layer.kind, ProjectKind::Overlay);
        assert_eq!(layer.base, "/a/base/path");
        let record: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(record_path(&state, root_str)).unwrap(),
        ).unwrap();
        let keys: std::collections::BTreeSet<_> = record.as_object().unwrap().keys().map(String::as_str).collect();
        assert_eq!(keys, ["root", "commonDir", "flags", "registeredAt", "seedNonce"].into_iter().collect());

        register_project(&state, &root, &RegisterOptions::default()).unwrap();
        assert_eq!(project_layer_of(&state, &root).unwrap().base, "/a/base/path");
        let layer_before = std::fs::read(&layer_file).unwrap();
        register_project(&state, &root, &RegisterOptions {
            kind: Some(ProjectKind::Overlay),
            base: Some("/a/base/path".into()),
            ..RegisterOptions::default()
        }).unwrap();
        let layer = project_layer_of(&state, &root).unwrap();
        assert_eq!(layer.root, root_str);
        assert_eq!(layer.kind, ProjectKind::Overlay);
        assert_eq!(layer.base, "/a/base/path");
        assert_eq!(std::fs::read(&layer_file).unwrap(), layer_before);
        assert!(unregister_project(&state, &root).unwrap());
        assert!(!layer_file.exists());
        assert!(!record_path(&state, root_str).exists());
    });

    cases.check("zit_register_project_over_accepts_linked_worktree", move || {
        use crate::support::{git, temp_tree, write};

        let tree = temp_tree("register-over-accepted");
        let state = tree.root.join("state");
        let main = tree.root.join("main");
        std::fs::create_dir_all(&main).unwrap();
        git(&main, &["init", "-q"]);
        write(&main, "a.rs", "fn a() {}\n");
        git(&main, &["add", "."]);
        git(&main, &["commit", "-q", "-m", "one"]);
        git(&main, &["worktree", "add", "-q", "--detach", "../wt", "HEAD"]);
        let main = std::fs::canonicalize(main).unwrap();
        let wt = std::fs::canonicalize(tree.root.join("wt")).unwrap();
        let opts = RegisterOptions {
            base: Some(main.to_str().unwrap().into()),
            kind: Some(ProjectKind::Overlay),
            ..RegisterOptions::default()
        };
        let vcs = ::ccvcslib::GitVcs::default();
        ::builder_registry::register_project_over(&state, &wt, &opts, &vcs).unwrap();
        let layer = project_layer_of(&state, &wt).unwrap();
        assert_eq!(layer.kind, ProjectKind::Overlay);
        assert_eq!(layer.base, main.to_str().unwrap());
        assert!(!copy_in_applies(&state, &wt));
        let file = layer_path(&state, wt.to_str().unwrap());
        let before = std::fs::read(&file).unwrap();
        ::builder_registry::register_project_over(&state, &wt, &opts, &vcs).unwrap();
        assert_eq!(std::fs::read(file).unwrap(), before);
    });
}
