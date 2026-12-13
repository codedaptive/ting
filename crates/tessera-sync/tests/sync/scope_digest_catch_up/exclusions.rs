use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_a_catch_up_sees_an_info_exclude_edit_made_while_nothing_watched", move || {
        let tree = temp_tree("scope-info-exclude-catch-up");
        let root = tree.root.join("repo");
        let vcs = GitVcs::default();
        let store = fixture(&root, &vcs, None);
        let exclude = vcs.ignore_rule_files(&root).unwrap().remove(0);
        std::fs::create_dir_all(exclude.parent().unwrap()).unwrap();
        let mut file = std::fs::OpenOptions::new().create(true).append(true).open(exclude).unwrap();
        writeln!(file, "gen.rs").unwrap();
        drop(file);
        catch_up_and_compare(&root, &tree.root.join("cold.db"), &store, &vcs);
    });

    cases.check("zit_a_catch_up_sees_a_core_excludes_file_edit_made_while_nothing_watched", move || {
        let tree = temp_tree("scope-core-excludes-catch-up");
        let root = tree.root.join("repo");
        let excludes = tree.root.join("global-excludes");
        let vcs = GitVcs::default();
        let store = fixture(&root, &vcs, Some(&excludes));
        std::fs::write(excludes, "gen.rs\n").unwrap();
        catch_up_and_compare(&root, &tree.root.join("cold.db"), &store, &vcs);
    });

    cases.check("zit_scope_digest_tracked_root_ignore_edit", move || {
        let tree = temp_tree("scope-root-ignore");
        let root = tree.root.join("repo");
        let vcs = GitVcs::default();
        let store = fixture(&root, &vcs, None);
        write(&root, ".gitignore", "# tracked scope\n");
        git(&root, &["add", ".gitignore"]);
        git(&root, &["commit", "-q", "-m", "track scope"]);
        sync_base(&root, &store, &mut None, &vcs, &options(&vcs), &mut |_| {}, None).unwrap();
        write(&root, ".gitignore", "gen.rs\n");
        catch_up_and_compare(&root, &tree.root.join("cold.db"), &store, &vcs);
    });

    cases.check("zit_scope_digest_bytes_are_pinned", move || {
        let cases = [
            (
                "plain root",
                false,
                false,
                "own\n",
                "ccting.json\0absent\0.gitignore\0absent\0rule\x004\0own\nrule\x007\0global\n",
            ),
            (
                "linked, different excludes",
                true,
                false,
                "own\n",
                "ccting.json\0absent\0.gitignore\0absent\0rule\x004\0own\nrule\x007\0global\ncommon-exclude\x005\0main\n",
            ),
            (
                "linked, identical excludes",
                true,
                false,
                "main\n",
                "ccting.json\0absent\0.gitignore\0absent\0rule\x005\0main\nrule\x007\0global\n",
            ),
            (
                "subfolder root",
                false,
                true,
                "main\n",
                "ccting.json\0absent\0.gitignore\0absent\0rule\x007\0global\ncommon-exclude\x005\0main\n",
            ),
        ];
        for (name, linked, subfolder, own, framed) in cases {
            let tree = temp_tree("scope-digest-bytes");
            let repo = tree.root.join("repo");
            write(&repo, "sub/keep.rs", "pub fn keep() {}\n");
            git(&repo, &["init", "-q"]);
            let global = tree.root.join("global-excludes");
            std::fs::write(&global, "global\n").unwrap();
            git(&repo, &["config", "core.excludesFile", global.to_str().unwrap()]);
            write(&repo, ".git/info/exclude", if linked { "main\n" } else { own });
            git(&repo, &["add", "sub/keep.rs"]);
            git(&repo, &["commit", "-q", "-m", "fixture"]);
            let root = if linked {
                let root = tree.root.join("linked");
                git(&repo, &["worktree", "add", "-q", "--detach", root.to_str().unwrap(), "HEAD"]);
                let exclude = GitVcs::default().ignore_rule_files(&root).unwrap().remove(0);
                std::fs::create_dir_all(exclude.parent().unwrap()).unwrap();
                std::fs::write(exclude, own).unwrap();
                root
            } else if subfolder {
                repo.join("sub")
            } else {
                repo
            };
            let store = Store::open_writer(&tree.root.join("index.db")).unwrap();
            let vcs = GitVcs::default();
            let result = index_repo(&root, &store, &options(&vcs), &mut NoSearchSink, &mut |_| {}, None)
                .unwrap_or_else(|error| panic!("{name}: index_repo failed: {error}"));
            assert!(result.success, "{name}: {result:?}");
            assert_eq!(store.metadata(SCOPE_DIGEST_KEY).unwrap().unwrap(), ::source_files_content::hash_content(framed), "{name}");
        }
    });

    cases.check("zit_scope_digest_linked_worktree_common_exclude", move || {
        let tree = temp_tree("scope-worktree-common");
        let root = tree.root.join("repo");
        write(&root, "keep.rs", "pub fn keep() {}\n");
        git(&root, &["init", "-q"]);
        git(&root, &["add", "keep.rs"]);
        git(&root, &["commit", "-q", "-m", "base"]);
        let linked = tree.root.join("linked");
        git(&root, &["worktree", "add", "-q", "--detach", linked.to_str().unwrap(), "HEAD"]);
        write(&linked, "generated.rs", "pub fn generated() {}\n");
        let vcs = GitVcs::default();
        let store = Store::open_writer(&tree.root.join("linked.db")).unwrap();
        assert!(index_repo(&linked, &store, &options(&vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
        assert!(store.file_by_path("generated.rs").unwrap().is_some());
        let before = store.metadata(SCOPE_DIGEST_KEY).unwrap().unwrap();
        write(&root, ".git/info/exclude", "generated.rs\n");
        assert!(sync_base(&linked, &store, &mut None, &vcs, &options(&vcs), &mut |_| {}, None).unwrap().success);
        assert_ne!(store.metadata(SCOPE_DIGEST_KEY).unwrap().unwrap(), before, "common exclude must change the stored digest");
        assert!(store.file_by_path("generated.rs").unwrap().is_none());
    });
}
