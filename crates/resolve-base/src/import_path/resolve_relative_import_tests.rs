// codechi:test zit
//! `resolve_relative_import`: a `./x` or `../x` specifier.

use super::resolve_relative_import::resolve_relative_import;
use super::test_fixture::project;
use crate::test_support::DiskFake;
use ::shared::Language;

#[test]
fn reads_from_the_importing_files_folder_suffixes_then_the_path_as_written() {
    let ctx = project(&["src/a/x.ts", "src/a/data.json", "src/b/index.ts"], &[]);
    let ts = Language::Typescript;
    assert_eq!(
        resolve_relative_import("./x", "src/a/main.ts", ts, &ctx).as_deref(),
        Some("src/a/x.ts")
    );
    assert_eq!(
        resolve_relative_import("./data.json", "src/a/main.ts", ts, &ctx).as_deref(),
        Some("src/a/data.json")
    );
    assert_eq!(
        resolve_relative_import("../b", "src/a/main.ts", ts, &ctx).as_deref(),
        Some("src/b/index.ts")
    );
}

#[test]
fn the_project_root_is_only_its_index_file() {
    let ctx = project(&["index.js", "x.js", "lib/a.js"], &[]);
    assert_eq!(
        resolve_relative_import("..", "lib/a.js", Language::Javascript, &ctx).as_deref(),
        Some("index.js")
    );
}

#[test]
fn a_specifier_that_climbs_out_of_the_project_or_names_nothing_is_none() {
    let ctx = project(&["a.ts"], &[]);
    assert_eq!(
        resolve_relative_import("../../x", "a.ts", Language::Typescript, &ctx),
        None
    );
    assert_eq!(
        resolve_relative_import("./missing", "a.ts", Language::Typescript, &ctx),
        None
    );
}

#[test]
fn zut_relative_import_escaping_the_root_resolves_to_nothing() {
    let fake = DiskFake::new(
        "/work/app",
        &[
            ("src/a.ts", "import '../../outside.ts';".to_string()),
            ("../outside.ts", "outside".to_string()),
        ],
        &[],
    );
    assert_eq!(
        resolve_relative_import("../../outside.ts", "src/a.ts", Language::Typescript, &fake),
        None
    );
}

#[test]
fn zut_relative_import_climbing_inside_the_root_resolves() {
    let fake = DiskFake::new(
        "/work/app",
        &[("src/b.ts", "export {};".to_string())],
        &[],
    );
    assert_eq!(
        resolve_relative_import("../b.ts", "src/a/x.ts", Language::Typescript, &fake).as_deref(),
        Some("src/b.ts")
    );
}

#[test]
fn an_emitted_extension_reaches_the_source() {
    let ctx = project(&["a/util.mts"], &[]);
    assert_eq!(
        resolve_relative_import("./util.mjs", "a/main.ts", Language::Typescript, &ctx).as_deref(),
        Some("a/util.mts")
    );
}
