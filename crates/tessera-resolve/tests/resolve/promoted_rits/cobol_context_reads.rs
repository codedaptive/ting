//! CICS detection and copybook lookup over a profiled real store.

use super::fixture::Indexed;
use ::resolve_frameworks::FrameworkRegistry;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::store_context::StoreContext;
use ::resolve_base::types::UnresolvedRef;
use ::shared_model::{EdgeKind, Language, NodeKind, ReferenceKind};

const PROGRAM: &str = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. SOURCE.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       COPY ALPHA.\n       COPY BETA.\n       COPY GAMMA.\n       PROCEDURE DIVISION.\n           STOP RUN.\n";
const COPYBOOK: &str = "       01 BOOK-RECORD PIC X(10).\n";

macro_rules! detect_rows {
    ($($name:ident: ($files:expr, $expected:expr, $kind_reads:expr)),+ $(,)?) => {
        pub(crate) const DETECT_ROWS: &[crate::Case] = &[
            $((stringify!($name), || {
                let index = Indexed::new(stringify!($name), $files);
                let direct = StoreContext::new(&index.store, &index.root);
                assert_eq!(direct.has_cobol_module(), $expected);
                let ctx = StoreContext::new(&index.store, &index.root);
                let cics = FrameworkRegistry::default().get("cics").unwrap();
                assert_eq!(cics.detect(&ctx), Ok($expected));
                let profile = ctx.profile();
                assert_eq!(profile.methods["has_cobol_module"].calls, 1);
                assert_eq!(profile.reads["all_files"].calls, 1);
                assert_eq!(profile.reads.get("nodes_by_kind").map_or(0, |r| r.calls), $kind_reads);
                assert!(!profile.reads.contains_key("nodes_by_file"));
                assert!(!profile.methods.contains_key("get_nodes_in_file"));
            }),)+
        ];
    };
}

detect_rows! {
    zit_detect_non_cobol: (&[("src/a.ts", "export const a = 1;\n"), ("src/b.py", "b = 2\n")], false, 0),
    zit_detect_cobol: (&[("app/cbl/SOURCE.cbl", PROGRAM)], true, 1),
}

pub(crate) const CASES: &[crate::Case] = &[
    ("zit_copybook_stem_index_is_built_once_per_context", || {
        let index = Indexed::new("copybook-stems", &[
            ("app/cbl/SOURCE.cbl", PROGRAM),
            ("app/cpy/z/ALPHA.CPY", COPYBOOK),
            ("app/cpy/a/alpha.cpy", COPYBOOK),
            ("app/cpy/BETA.cpy", COPYBOOK),
            ("app/cpy/GAMMA.cpy", COPYBOOK),
        ]);
        let direct = StoreContext::new(&index.store, &index.root);
        assert_eq!(direct.indexed_files_by_stem("Alpha"), vec!["app/cpy/a/alpha.cpy", "app/cpy/z/ALPHA.CPY"]);
        let ctx = StoreContext::new(&index.store, &index.root);
        let resolver = JsImportResolver::new();
        let source = index.named("app/cbl/SOURCE.cbl", "SOURCE");
        for (member, expected) in [
            ("ALPHA", "app/cpy/a/alpha.cpy"),
            ("BETA", "app/cpy/BETA.cpy"),
            ("GAMMA", "app/cpy/GAMMA.cpy"),
        ] {
            let reference = UnresolvedRef {
                from_node_id: source.id.clone(),
                reference_name: member.into(),
                reference_kind: ReferenceKind::Edge(EdgeKind::Imports),
                line: 1,
                column: 0,
                file_path: "app/cbl/SOURCE.cbl".into(),
                language: Language::Cobol,
                candidates: None,
                row_id: None,
                name_tail: None,
            };
            let found = resolver.resolve_via_import(&reference, &ctx).unwrap();
            let node = index.store.node_by_id(&found.target_node_id).unwrap().unwrap();
            assert_eq!((node.kind, node.file_path.as_str()), (NodeKind::File, expected), "{member}");
        }
        let profile = ctx.profile();
        assert_eq!(profile.methods["indexed_files_by_stem"].calls, 3);
        assert_eq!(profile.methods["indexed_files_by_stem"].memo_hits, 2);
    }),
];
