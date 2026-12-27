// codechi:test zut
use super::with_sparse_view;
use super::sparse_vcs::SparseVcs;
use crate::temp_dir;

#[test]
fn with_sparse_view_routes_only_left_out_files_and_their_folders_to_head() {
    let top = temp_dir("sparse-view");
    std::fs::create_dir_all(top.join(".jj/working_copy")).unwrap();
    std::fs::write(
        top.join(".jj/working_copy/tree_state"),
        b"\x1a\x1b\x0a\x13src/bin/tools/other\x0a\x04src2",
    ).unwrap();
    let vcs = SparseVcs {
        top: top.to_path_buf(),
        leaves_out: |_, _| unreachable!(),
    };
    with_sparse_view(&vcs, &top.join("src"), |files, folder| {
        assert_eq!(folder, top.join("src"));
        assert_eq!(files.root, &*top);
        assert_eq!(files.revision.unwrap().0, "0123456789abcdef");
        for (path, held) in [
            ("src/bin", false),
            ("src/bin/tools", false),
            ("src/bin/tools/run", false),
            ("src/bin/tools/other", true),
            ("src2/bin/tools/run", true),
        ] {
            assert_eq!((files.held.unwrap().is_held)(path), held, "{path}");
        }
    });
}
