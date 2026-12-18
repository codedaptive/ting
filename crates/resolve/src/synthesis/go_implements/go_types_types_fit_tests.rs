// codechi:test zit
//! Fork 4fdda779 callback-synthesizer.ts:1384-1415 (`aliases`, `typeParameters`, `typesFit`).

use super::go_implements_fixture_tests::Go;
use ::shared::NodeKind;

const CACHE_GO: &str = "package pkg\ntype Cache[K comparable] struct {}\ntype ID = string\n";

mod integration {
    use super::*;

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_go_types_types_fit() {
        let rows: &[(&str, &str, &str, bool)] = &[
            ("same types across packages", "(ctx context.Context) error", "(ctx caddy.Context) error", true),
            ("another type", "(r *http.Request) bool", "(hello *tls.ClientHelloInfo) bool", false),
            ("another count", "(a int) error", "(a, b string) error", true),
            ("a true alias", "(id string) error", "(id ID) error", true),
            ("a type parameter of the implementer", "(id string) error", "(key K) error", true),
            ("a func type", "(cb func(int)) error", "(cb func(string)) error", true),
            ("unread", "(id string) error", "func()", true),
        ];
        for (case, wanted, declared, fits) in rows {
            let go = Go::default()
                .ty("I", NodeKind::Interface, "pkg/i.go", 1, &[("Do", wanted)])
                .ty("Cache", NodeKind::Struct, "pkg/cache.go", 2, &[("Do", declared)])
                .ty("ID", NodeKind::TypeAlias, "pkg/cache.go", 3, &[])
                .file("pkg/cache.go", CACHE_GO);
            let got = go.with_types(|types| {
                let node = |id: &str| types.implementers.iter().chain(&types.interfaces).find(|n| n.id == id).unwrap().clone();
                types.types_fit(&node("Cache"), &node("I"))
            });
            assert_eq!(got, *fits, "{case}");
        }
    }
}
