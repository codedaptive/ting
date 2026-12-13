use crate::nav_cli_command_tests::integration::serve;
use ::index::{build_project_index, IndexOptions};
use ::store::location::database_path;
use serde_json::Value;
use shared::test_support::TempDir;
use std::time::Duration;

/// The fork's fixture (cli-implementations.test.ts:42-79): a Cargo workspace with a trait in `api`, a real
/// implementor and a `#[cfg(test)]` mock in `store-real`, a crate that only uses the trait, and a TypeScript
/// chain (`Shape` <- `Square` <- `Cube`) with a mock under `__tests__/`.
const FIXTURE: &[(&str, &str)] = &[
    ("Cargo.toml", "[workspace]\nmembers = [\"api\", \"store-real\", \"app\"]\n"),
    ("api/Cargo.toml", "[package]\nname = \"api\"\nversion = \"0.1.0\"\n"),
    ("api/src/lib.rs", "pub trait Store {\n    fn put(&self, key: &str);\n}\n"),
    ("store-real/Cargo.toml", "[package]\nname = \"store-real\"\nversion = \"0.1.0\"\n[dependencies]\napi = { path = \"../api\" }\n"),
    ("store-real/src/lib.rs", concat!(
        "use api::Store;\n",
        "pub struct RealStore { pub n: u8 }\n",
        "impl Store for RealStore { fn put(&self, key: &str) { let _ = key; } }\n",
        "\n",
        "#[cfg(test)]\n",
        "mod tests {\n",
        "    use api::Store;\n",
        "    struct MockStore { n: u8 }\n",
        "    impl Store for MockStore { fn put(&self, _key: &str) {} }\n",
        "    #[test]\n",
        "    fn mock_puts() { MockStore { n: 0 }.put(\"k\"); }\n",
        "}\n",
    )),
    ("app/Cargo.toml", "[package]\nname = \"app\"\nversion = \"0.1.0\"\n[dependencies]\napi = { path = \"../api\" }\nstore-real = { path = \"../store-real\" }\n"),
    ("app/src/lib.rs", concat!(
        "use api::Store;\n",
        "pub fn save(store: &dyn Store) { store.put(\"a\"); }\n",
        "pub fn build() -> store_real::RealStore { store_real::RealStore { n: 0 } }\n",
    )),
    ("ts/shapes.ts", concat!(
        "export interface Shape { area(): number; }\n",
        "export class Square implements Shape { area() { return 1; } }\n",
        "export class Cube extends Square { volume() { return 1; } }\n",
        "export function measure(s: Shape) { return s.area(); }\n",
    )),
    ("ts/__tests__/mock-shape.ts", concat!(
        "import { Shape } from '../shapes';\n",
        "export class MockShape implements Shape { area() { return 0; } }\n",
    )),
];

/// Each test process owns its fixture, including when cjin runs them concurrently.
fn fixture() -> TempDir {
    let dir = TempDir::new("nav-implementations");
    let root = &dir.path;
    for (path, text) in FIXTURE {
        let path = root.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    let db = database_path(root);
    std::fs::create_dir_all(db.parent().unwrap()).unwrap();
    build_project_index(root, &db, &IndexOptions::default(), Duration::from_secs(30), &mut |_| {}, None)
        .unwrap();
    dir
}

/// `implementations -p <fixture> <args>` (the fork's `run`, lines 26-32), answered by the server.
fn run_fixture(args: &[&str]) -> (i32, String, String) {
    let dir = fixture();
    let mut full = vec!["-p", dir.path.to_str().unwrap()];
    full.extend_from_slice(args);
    serve("implementations", &full, &dir.path)
}

/// The fork's `json` (lines 34-38): `--json`, status 0, stdout parsed.
fn json(args: &[&str]) -> Value {
    let mut full = args.to_vec();
    full.push("--json");
    let (code, out, err) = run_fixture(&full);
    assert_eq!(code, 0, "{err}");
    serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {out}"))
}

/// The line whose whitespace-separated words are `words`: the fork's `\s+` regexes, one line each.
fn line_of<'a>(out: &'a str, words: &[&str]) -> Option<&'a str> {
    out.lines().find(|line| line.split_whitespace().eq(words.iter().copied()))
}

fn rows_of(definition: &Value) -> &Vec<Value> {
    definition["implementations"].as_array().unwrap()
}

#[path = "implementors.rs"]
mod implementors;
