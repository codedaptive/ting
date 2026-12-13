//! A bare Rust name reaches only what is in scope. `Some(x)` / `Ok(x)` are the prelude's: ripgrep bound every one to
//! its own `EncodingMode::Some` and `ParseResult::Ok` variants, serde its `Ok`/`Result` to the structs its
//! macro-hygiene test declares. A variant needs a `use` of it or its enum's `*` (fork `rust-prelude-scope.test.ts`).

use ::shared_model::EdgeKind;
use ::shared_model::NodeKind;

use crate::support::e2e::Graph;

const LOWARGS: &str = "pub enum EncodingMode {\n    Auto,\n    Some(u8),\n    Disabled,\n}\npub enum ParseResult<T> {\n    Ok(T),\n    Err(String),\n}\n";
const DECOMPRESS: &str = "pub fn find(cmd: u8) -> Option<u8> {\n    if cmd > 0 { return Some(cmd); }\n    let r: std::result::Result<u8, ()> = Ok(cmd);\n    None\n}\n";

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_the_prelude_a_used_variant_a_same_file_item", || {
        let g = Graph::index(&[
            ("Cargo.toml", "[package]\nname = \"app\"\nversion = \"0.1.0\"\n"),
            ("src/lowargs.rs", LOWARGS),
            ("src/hygiene.rs", "struct Ok;\nstruct Result;\nfn local() -> Ok { Ok }\n"),
            ("src/decompress.rs", DECOMPRESS),
            ("src/error.rs", "pub struct Error;\npub type Result<T> = std::result::Result<T, Error>;\n"),
            ("src/api.rs", "pub fn load() -> crate::error::Result<u8> { unimplemented!() }\n"),
            ("src/modes.rs", "use crate::lowargs::EncodingMode::*;\npub fn pick() -> crate::lowargs::EncodingMode { Some(1) }\n"),
        ]);
        let kinds = [
            EdgeKind::Calls,
            EdgeKind::References,
            EdgeKind::Instantiates,
        ];
        let targets = |f: &str| -> Vec<String> {
            let from = |n: &::shared_model::Node| n.name == f && n.kind == NodeKind::Function;
            g.out_of(from, &kinds)
                .into_iter()
                .map(|(_, t)| format!("{}:{}", t.kind.as_str(), t.qualified_name))
                .collect()
        };
        // Prelude `Some` / `Ok`, not the project's variants or structs.
        let prelude: Vec<String> = targets("find")
            .into_iter()
            .filter(|t| ["Some", "Ok", "Result"].iter().any(|w| t.contains(w)))
            .collect();
        assert_eq!(prelude, Vec::<String>::new());
        // `use EncodingMode::*` brings the variant in.
        assert!(
            targets("pick").contains(&"enum_member:EncodingMode::Some".to_string()),
            "{:?}",
            targets("pick")
        );
        // A path (`crate::error::Result`) is not a prelude lookup, so it still links.
        assert!(
            targets("load").iter().any(|t| t.ends_with(":Result")),
            "{:?}",
            targets("load")
        );
        // A same-file struct still shadows the prelude.
        assert!(
            targets("local").contains(&"struct:Ok".to_string()),
            "{:?}",
            targets("local")
        );
    }),
];
