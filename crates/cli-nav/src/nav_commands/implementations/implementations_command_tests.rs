// codechi:test rit
//! Argument handling (fork 4fdda779 src/bin/codegraph.ts:2905-2911) and the fork's own `codegraph implementations`
//! tests (4fdda779 __tests__/cli-implementations.test.ts:109-170) on its fixture (beforeAll, lines 40-82), indexed
//! for real and answered as the server answers (`serve`).

use super::implementations_command;
use ::cli_support::UNICODE_GLYPHS;
use std::path::Path;

fn run(args: &[&str]) -> (i32, String, String) {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = implementations_command(&args.iter().map(|s| (*s).to_string()).collect::<Vec<_>>(), Path::new("/unused"), &UNICODE_GLYPHS, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn zut_help_flags_write_help_to_stdout() {
    for flag in ["--help", "-h"] {
        let (code, out, err) = run(&[flag]);
        assert_eq!(code, 0);
        assert!(out.starts_with(&format!("Usage: {} implementations [options] <symbol>\n", ::shared::PROGRAM_NAME)));
        assert_eq!(err, "");
    }
}

#[test]
fn zut_unknown_option_is_an_error() {
    assert_eq!(run(&["--bogus"]), (1, "".into(), "error: unknown option '--bogus'\n".into()));
}

#[test]
fn zut_missing_symbol_is_an_error() {
    assert_eq!(run(&[]), (1, "".into(), "error: missing required argument 'symbol'\n".into()));
}

#[test]
fn zut_too_many_arguments_are_an_error() {
    assert_eq!(run(&["One", "Two"]), (1, "".into(), "error: too many arguments for 'implementations'. Expected 1 argument but got 2.\n".into()));
}

mod integration {
    use super::*;
    use crate::nav_commands::nav_cli_command_tests::integration::serve;
    use ::index::{build_project_index, IndexOptions};
    use ::store::location::database_path;
    use serde_json::Value;
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    use std::sync::OnceLock;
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

    /// The fixture, indexed once per test binary. A static is never dropped, so the folder is named after this
    /// worktree rather than the process and cleared before the build: one folder per worktree, not one per run.
    fn fixture() -> &'static str {
        static ROOT: OnceLock<String> = OnceLock::new();
        ROOT.get_or_init(|| {
            let mut hasher = DefaultHasher::new();
            env!("CARGO_MANIFEST_DIR").hash(&mut hasher);
            let raw = std::env::temp_dir().join(format!("ccting-nav-implementations-{:x}", hasher.finish()));
            let _ = std::fs::remove_dir_all(&raw);
            std::fs::create_dir_all(&raw).unwrap();
            let root = std::fs::canonicalize(&raw).unwrap();
            for (path, text) in FIXTURE {
                let path = root.join(path);
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(path, text).unwrap();
            }
            let db = database_path(&root);
            std::fs::create_dir_all(db.parent().unwrap()).unwrap();
            build_project_index(&root, &db, &IndexOptions { files: Some(&::source_files::DiskFileSource), ..IndexOptions::default() }, Duration::from_secs(30), &mut |_| {}, None)
                .unwrap();
            root.to_str().unwrap().to_string()
        })
    }

    /// `implementations -p <fixture> <args>` (the fork's `run`, lines 26-32), answered by the server.
    fn run_fixture(args: &[&str]) -> (i32, String, String) {
        let mut full = vec!["-p", fixture()];
        full.extend_from_slice(args);
        serve("implementations", &full, Path::new(fixture()))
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

    /// Fork lines 110-129.
    #[test]
    fn rit_lists_a_traits_implementors_and_marks_the_cfg_test_mock_as_test_code() {
        let out = json(&["Store"]);
        assert_eq!(out["ambiguous"], false);
        assert_eq!(out["definitions"].as_array().unwrap().len(), 1);
        let def = &out["definitions"][0];
        assert_eq!(def["definition"]["kind"], "trait");
        assert_eq!(def["directSubtypes"], 2);
        let mut rows: Vec<_> = rows_of(def)
            .iter()
            .map(|r| (
                r["name"].as_str().unwrap().to_string(),
                r["relation"].as_str().unwrap().to_string(),
                r["test"].as_bool().unwrap(),
                format!("{}:{}", r["filePath"].as_str().unwrap(), r["startLine"]),
            ))
            .collect();
        rows.sort();
        assert_eq!(rows, [
            ("MockStore".to_string(), "implements".to_string(), true, "store-real/src/lib.rs:8".to_string()),
            ("RealStore".to_string(), "implements".to_string(), false, "store-real/src/lib.rs:2".to_string()),
        ]);
        let names: Vec<_> = rows_of(def).iter().map(|r| r["name"].as_str().unwrap()).collect();
        for dependent in ["save", "build", "put"] {
            assert!(!names.contains(&dependent), "{names:?}");
        }
    }

    /// Fork lines 131-138.
    #[test]
    fn rit_prints_one_line_per_implementor_with_its_location_and_a_test_tag() {
        let (code, out, err) = run_fixture(&["Store"]);
        assert_eq!(code, 0, "{err}");
        assert!(out.contains("Implementations of trait Store (rust)"), "{out}");
        assert!(line_of(&out, &["struct", "RealStore", "implements", "store-real/src/lib.rs:2"]).is_some(), "{out}");
        assert!(line_of(&out, &["struct", "MockStore", "implements", "store-real/src/lib.rs:8", "[test]"]).is_some(), "{out}");
        assert!(!out.contains("save"), "{out}");
    }

    /// Fork lines 140-157.
    #[test]
    fn rit_lists_direct_implementors_by_default_and_follows_subclasses_with_depth() {
        let direct = json(&["Shape"]);
        let direct_rows = rows_of(&direct["definitions"][0]);
        let mut pairs: Vec<_> = direct_rows
            .iter()
            .map(|r| (r["name"].as_str().unwrap().to_string(), r["depth"].as_u64().unwrap()))
            .collect();
        pairs.sort();
        assert_eq!(pairs, [("MockShape".to_string(), 1), ("Square".to_string(), 1)]);
        assert_eq!(direct_rows.iter().find(|r| r["name"] == "MockShape").unwrap()["test"], true);

        let deep = json(&["Shape", "--depth", "2"]);
        let deep_rows: Vec<_> = rows_of(&deep["definitions"][0])
            .iter()
            .map(|r| (
                r["name"].as_str().unwrap().to_string(),
                r["depth"].as_u64().unwrap(),
                r["relation"].as_str().unwrap().to_string(),
                r.get("via").map(|via| via.as_str().unwrap().to_string()),
            ))
            .collect();
        let mut first = deep_rows[..2].to_vec();
        first.sort();
        assert_eq!(first, [
            ("MockShape".to_string(), 1, "implements".to_string(), None),
            ("Square".to_string(), 1, "implements".to_string(), None),
        ]);
        assert_eq!(deep_rows[2..], [("Cube".to_string(), 2, "extends".to_string(), Some("Square".to_string()))]);

        let (_, text, _) = run_fixture(&["Shape", "-d", "2"]);
        let cube = line_of(&text, &["class", "Cube", "extends", "Square", "ts/shapes.ts:3"]);
        assert!(cube.is_some_and(|line| line.starts_with("    class") && line.contains("extends Square")), "{text}");
    }

    /// Fork lines 159-163.
    #[test]
    fn rit_says_so_when_the_symbol_is_not_a_type() {
        let (code, out, err) = run_fixture(&["measure"]);
        assert_eq!(code, 0, "{err}");
        assert!(out.contains("not a type something can implement or extend"), "{out}");
    }

    /// Fork lines 165-169.
    #[test]
    fn rit_says_so_when_the_symbol_is_unknown() {
        let (code, out, err) = run_fixture(&["NoSuchType"]);
        assert_eq!(code, 0, "{err}");
        assert!(out.contains("not found"), "{out}");
    }
}
