//! `config_file_digest`: the digest of what resolution reads from one module-config file, chosen by its name.

use std::path::Path;

use super::cargo_manifest_fields::cargo_manifest_fields;
use resolve_module_walk::go_mod_module_path;
use super::module_config_digest::module_config_digest;
use super::sha256_prefix::sha256_prefix;
use resolve_base_config::read_compile_db_include_dirs;

/// The entry for the config at project-relative `rel` holding `text`, chosen by its last path segment (fork 4fdda779
/// src/resolution/index.ts:314-320, `moduleConfigDigest`):
/// - `go.mod`: its module path alone, `""` when it has no `module` directive, so a `go` version or `require` edit
///   moves nothing;
/// - `Cargo.toml`: `cargo_manifest_fields` (members, package name, target paths, dependencies; index.ts:323-329, and
///   the `[lib]` name after them), so a version, edition or profile edit moves nothing;
/// - `compile_commands.json`: the include directories it names, project-relative to `root`, one per line; none when
///   it cannot be read or there is no `root` (the fork's `?? []`), so a flag other than an include moves nothing;
/// - any other file (a tsconfig, a jsconfig, or an `extends` target of any name): what `module_config_digest` covers.
pub(super) fn config_file_digest(rel: &str, text: &str, root: Option<&Path>) -> String {
    match rel.rsplit('/').next() {
        Some("go.mod") => sha256_prefix(&go_mod_module_path(text).unwrap_or_default()),
        Some("Cargo.toml") => sha256_prefix(&cargo_manifest_fields(text)),
        Some("compile_commands.json") => sha256_prefix(
            &root
                .and_then(|root| read_compile_db_include_dirs(text, root))
                .unwrap_or_default()
                .join("\n"),
        ),
        _ => module_config_digest(text),
    }
}
