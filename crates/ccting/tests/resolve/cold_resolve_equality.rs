// codechi:test zit
use crate::support::cold_index::cold_index;

const TYPESCRIPT: &[(&str, &str)] = &[
    ("src/main.ts", "import { helper, Base, Shape } from './util';\nexport class Child extends Base implements Shape {}\nexport function run() { helper(); missing(); }\n"),
    ("src/util.ts", "export function helper() { return 1; }\nexport class Base {}\nexport interface Shape {}\n"),
];

const RUST: &[(&str, &str)] = &[
    ("Cargo.toml", "[package]\nname = \"sample\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
    ("src/lib.rs", "mod a;\n#[path = \"x/b.rs\"] mod b;\nuse crate::a::thing;\npub fn run() { thing(); b::other(); }\n"),
    ("src/a.rs", "pub fn thing() {}\n"),
    ("src/x/b.rs", "pub fn other() {}\n"),
];

const C: &[(&str, &str)] = &[
    ("src/main.c", "#include \"x.h\"\nint run(void) { return helper(); }\n"),
    ("src/x.h", "int helper(void);\n"),
];

const SWIFT: &[(&str, &str)] = &[
    ("Sources/App/Use.swift", "func usePdefault() { Conf.pdefault() }\n"),
    ("Sources/App/Proto.swift", "protocol Proto {}\nextension Proto { static func pdefault() {} }\nclass Conf: Proto {}\n"),
];

const DECLARED: &[(&str, &str)] = &[
    ("src/probe.ts", "export function probe() { return suiteHelper(); }\n"),
    ("test/fixture.ts", "export function suiteHelper() { return 1; }\n"),
    ("src/testing/support.ts", "export function support() { return probe(); }\n"),
    ("src/app.ts", "export function app() { return probe(); }\n"),
];

#[test]
fn cold_resolve_matches_the_store_path() {
    let fixtures: &[(&str, &[(&str, &str)], &[&str])] = &[
        ("typescript", TYPESCRIPT, &[]),
        ("rust", RUST, &[]),
        ("c", C, &[]),
        ("swift", SWIFT, &[]),
        ("declared-test", DECLARED, &["src/probe.ts"]),
    ];
    assert!(!::shared::is_test_path("src/probe.ts"));
    for &(name, files, declared) in fixtures {
        for workers in [1, 4] {
            for batch in [1, 10_000] {
                let (expected, actual, resolved) = cold_index(files, declared, workers, batch);
                assert!(resolved > 0, "{name}, workers={workers}, batch={batch}: no resolved references");
                assert_eq!(actual.edges, expected.edges, "{name}, workers={workers}, batch={batch}: edges");
                assert_eq!(actual.references, expected.references, "{name}, workers={workers}, batch={batch}: references");
                if name == "declared-test" {
                    let (without_declaration, _, _) = cold_index(files, &[], workers, batch);
                    assert_ne!(expected.edges, without_declaration.edges, "declaration must affect resolution");
                }
            }
        }
    }
}
