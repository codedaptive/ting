//! source-files/extract -> index/resolve -> Store: angle includes scope an sds rename to its includer.

use crate::promoted_rits::fixture;

use ::shared_model::{EdgeKind, NodeKind};
use fixture::Indexed;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_cpp_includer_angle_sds_rename_stays_in_the_including_file", || {
        let index = Indexed::new("cpp-includer-angle-sds-16090", &[
            ("deps/hiredis/sdscompat.h", "#define sds hisds\n"),
            ("deps/hiredis/sds.h", "typedef char *hisds;\n"),
            ("src/sds.h", "typedef char *sds;\n"),
            ("src/redis-cli.c", "#include <sdscompat.h>\n#include \"../deps/hiredis/sds.h\"\nstruct S {\n    sds x;\n};\n"),
            ("src/server.h", "#include \"sds.h\"\nstruct client {\n    sds q;\n};\n"),
        ]);
        assert_eq!(index.result.files_indexed, 5);

        let renamed = index.named("deps/hiredis/sds.h", "hisds");
        let written = index.named("src/sds.h", "sds");
        assert_eq!(renamed.kind, NodeKind::TypeAlias);
        assert_eq!(renamed.qualified_name, "hisds");
        assert_eq!(written.kind, NodeKind::TypeAlias);
        assert_eq!(written.qualified_name, "sds");
        assert_ne!(renamed.id, written.id);

        // Both the extracted include and its persisted file target must exist: the rename alone is not the setup.
        let includes: Vec<_> = index.store.nodes_by_file("src/redis-cli.c").unwrap()
            .into_iter().filter(|node| node.kind == NodeKind::Import && node.name == "sdscompat.h")
            .collect();
        assert_eq!(includes.len(), 1, "one extracted angle include: {includes:?}");
        // Import references originate at the file's semantic scope, not at the extracted Import node.
        let include_edges: Vec<_> = index.edges("src/redis-cli.c", EdgeKind::Imports)
            .into_iter().filter(|(edge, _)| edge.metadata.as_ref().is_some_and(|meta| meta["refName"] == "sdscompat.h"))
            .collect();
        assert_eq!(include_edges.len(), 1, "one persisted angle include: {include_edges:?}");
        let (include, compat) = &include_edges[0];
        assert_eq!(compat.kind, NodeKind::File);
        assert_eq!(compat.file_path, "deps/hiredis/sdscompat.h");
        let source = index.store.node_by_id(&include.source).unwrap().unwrap();
        assert_eq!(source.kind, NodeKind::File);
        assert_eq!(source.file_path, "src/redis-cli.c");
        let metadata = include.metadata.as_ref().unwrap();
        assert_eq!(metadata["resolvedBy"], "file-path");
        assert_eq!(metadata["confidence"], 0.85);

        // Same cold index, same written type, two real competing aliases: only redis-cli sees the rename.
        for (file, holder, target) in [
            ("src/redis-cli.c", "S", &renamed),
            ("src/server.h", "client", &written),
        ] {
            let holder = index.named(file, holder);
            assert_eq!(holder.kind, NodeKind::Struct);
            let edges: Vec<_> = index.store.edges_out(&holder.id, &[EdgeKind::References]).unwrap()
                .into_iter().filter(|edge| edge.metadata.as_ref().is_some_and(|meta| meta["refName"] == "sds"))
                .collect();
            assert_eq!(edges.len(), 1, "one declared sds from {file}: {edges:?}");
            assert_eq!(edges[0].target, target.id, "declared sds target from {file}");
            let metadata = edges[0].metadata.as_ref().unwrap();
            assert_eq!(metadata["resolvedBy"], "qualified-name");
            assert_eq!(metadata["confidence"], 0.9);
        }
    }),
];
