// codechi:test zut
use super::config_file_digest;
use std::path::Path;

#[test]
fn zut_config_file_digest_go_module_path() {
    assert_eq!(config_file_digest("go.mod", "module example.com/app\ngo 1.21\n", None), "f1dcc2e54bf34dda");
}

#[test]
fn zut_config_file_digest_nested_go_module_path() {
    assert_eq!(config_file_digest("svc/go.mod", "module example.com/app\n", None), "f1dcc2e54bf34dda");
}

#[test]
fn zut_config_file_digest_go_comment_without_directive() {
    assert_eq!(config_file_digest("go.mod", "// module example.com/app\n", None), "e3b0c44298fc1c14");
}

#[test]
fn zut_config_file_digest_quoted_go_module_path() {
    assert_eq!(config_file_digest("go.mod", "module \"example.com/app\"\n", None), "f1dcc2e54bf34dda");
}

#[test]
fn zut_config_file_digest_tsconfig_dispatch() {
    let text = r#"{"extends":"./base.json","compilerOptions":{"baseUrl":".","paths":{"@a/*":["src/a/*"]}}}"#;
    assert_eq!(config_file_digest("tsconfig.json", text, None), "0051c2d1f90c89a8");
}

const CARGO: &str = "[workspace]\nmembers = [\"crates/core\"]\n[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[lib]\npath = \"src/lib.rs\"\n[dependencies]\nserde = \"1\"\n";

#[test]
fn zut_cargo_digest_ignores_version_edition_and_profile() {
    let edited = "[workspace]\nmembers = [\"crates/core\"]\n[package]\nname = \"app\"\nversion = \"0.2.0\"\nedition = \"2024\"\n[lib]\npath = \"src/lib.rs\"\n[dependencies]\nserde = \"1\"\n[profile.release]\nopt-level = 3\n";
    assert_eq!(config_file_digest("Cargo.toml", CARGO, None), config_file_digest("Cargo.toml", edited, None));
}

#[test]
fn zut_cargo_digest_changes_with_dependency() {
    let edited = format!("{CARGO}other = \"1\"\n");
    assert_ne!(config_file_digest("Cargo.toml", CARGO, None), config_file_digest("Cargo.toml", &edited, None));
}

#[test]
fn zut_cargo_digest_changes_with_package_name() {
    assert_ne!(config_file_digest("Cargo.toml", CARGO, None), config_file_digest("Cargo.toml", &CARGO.replace("name = \"app\"", "name = \"other\""), None));
}

#[test]
fn zut_cargo_digest_changes_with_workspace_member() {
    assert_ne!(config_file_digest("Cargo.toml", CARGO, None), config_file_digest("Cargo.toml", &CARGO.replace("crates/core", "crates/new"), None));
}

#[test]
fn zut_cargo_digest_changes_with_lib_path() {
    assert_ne!(config_file_digest("Cargo.toml", CARGO, None), config_file_digest("Cargo.toml", &CARGO.replace("src/lib.rs", "src/other.rs"), None));
}

const COMPILE_DB: &str = r#"[{"directory":"/proj","arguments":["cc","-Iinclude","-isystem","third_party/x","-O2","-c","src/a.c"]}]"#;

#[test]
fn zut_compile_db_digest_matches_fork_include_dirs() {
    // Fork 4fdda779 readCompileDbIncludeDirs, joined and hashed from Node.
    assert_eq!(config_file_digest("compile_commands.json", COMPILE_DB, Some(Path::new("/proj"))), "5c58823b05a69447");
}

const RELATIVE_COMPILE_DB: &str = r#"[{"directory":"build","arguments":["cc","-Iinclude","-O2","-c","src/a.c"]}]"#;

#[test]
fn zut_compile_db_digest_changes_with_include_directory() {
    let edited = RELATIVE_COMPILE_DB.replace("-Iinclude", "-Iother");
    assert_ne!(config_file_digest("compile_commands.json", RELATIVE_COMPILE_DB, Some(Path::new("/proj"))), config_file_digest("compile_commands.json", &edited, Some(Path::new("/proj"))));
}

#[test]
fn zut_compile_db_digest_ignores_unrelated_flags() {
    let edited = RELATIVE_COMPILE_DB.replace("-O2", "-O3");
    assert_eq!(config_file_digest("compile_commands.json", RELATIVE_COMPILE_DB, Some(Path::new("/proj"))), config_file_digest("compile_commands.json", &edited, Some(Path::new("/proj"))));
}

#[test]
fn zut_compile_db_without_root_hashes_empty() {
    assert_eq!(config_file_digest("compile_commands.json", COMPILE_DB, None), "e3b0c44298fc1c14");
}
