//! Integration tests joining resolve-base's import/config readers and `StoreContext` with a real store and disk
//! files, for two lexical-root cases. The relative-import reader is reached through public `resolve_import_path`;
//! outside-root config reads intentionally differ from import existence probes.

use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_path::resolve_import_path;
use ::resolve_base::path_aliases::load_project_aliases;
use ::resolve_base::project_config::ProjectConfig;
use ::resolve_base::store_context::StoreContext;
use ::resolve_base::test_support::TempStore;
use ::shared_model::Language;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_store_context_lexical_root_relative_import_rejects_existing_outside_file", || {
        let t = TempStore::new("rit-lexical-root-import");
        t.write("src/a.ts", "import '../../outside.ts';");
        t.write("src/inside.ts", "export const inside = 1;");
        t.write("../outside.ts", "export const outside = 2;");
        let ctx = StoreContext::new(&t.store, t.root());
        let cfg = ProjectConfig::default();

        assert_eq!(
            ctx.read_file("../outside.ts").as_deref(),
            Some("export const outside = 2;"),
            "the escaped target exists and is readable, rather than merely missing"
        );
        assert_eq!(
            resolve_import_path("./inside", "src/a.ts", Language::Typescript, &ctx, &cfg).as_deref(),
            Some("src/inside.ts"),
            "the same real-store context resolves an in-root relative import"
        );
        assert_eq!(
            resolve_import_path(
                "../../outside.ts",
                "src/a.ts",
                Language::Typescript,
                &ctx,
                &cfg
            ),
            None
        );
        assert!(ctx.take_error().is_none());
    }),
    ("rit_store_context_lexical_root_extends_outside_preserves_paths_and_base_url", || {
        let t = TempStore::new("rit-lexical-root-extends");
        t.write("tsconfig.json", r#"{"extends":"../base.json"}"#);
        t.write(
            "../base.json",
            r#"{"compilerOptions":{"baseUrl":"shared","paths":{"@shared/*":["lib/*"]}}}"#,
        );
        let ctx = StoreContext::new(&t.store, t.root());

        assert!(
            !ctx.file_exists("../base.json"),
            "an import-style existence probe refuses the outside-root config"
        );
        let aliases = load_project_aliases(&ctx, "").expect("read the outside-root extends target");
        assert!(aliases.declares_base_url);
        assert_eq!(aliases.base_url, "../shared");
        assert_eq!(aliases.patterns.len(), 1);
        let pattern = &aliases.patterns[0];
        assert_eq!(pattern.prefix, "@shared/");
        assert_eq!(pattern.suffix, "");
        assert!(pattern.has_wildcard);
        assert_eq!(pattern.replacements, ["lib/*"]);
        assert!(ctx.take_error().is_none());
    }),
];
