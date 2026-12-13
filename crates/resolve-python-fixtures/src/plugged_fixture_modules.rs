//! The fixture modules the `conftest.py` files above a test pull in.

use std::sync::LazyLock;

use ::regex::Regex;
use resolve_base_model::context::ResolutionContext;

/// Fork `^\s*from\s+([\w.]+)\s+import\s+\*` with the `m` flag (name-matcher.ts:4724), `\w` ASCII.
static STAR_IMPORT: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?m)^\s*from\s+([A-Za-z0-9_.]+)\s+import\s+\*").ok());
/// Fork `^\s*pytest_plugins\s*=\s*[[(]([^\])]*)[\])]` with the `m` flag (name-matcher.ts:4725).
static PLUGINS: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?m)^\s*pytest_plugins\s*=\s*[\[(]([^\])]*)[\])]").ok());
/// Fork `["']([\w.]+)["']` (name-matcher.ts:4726), `\w` ASCII.
static PLUGIN: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r#"["']([A-Za-z0-9_.]+)["']"#).ok());

/// The module files (`tests/fixtures/cli.py`) that the `conftest.py` of `file_path`'s directory and of each directory
/// above it, nearest first, star-import (`from tests.fixtures.cli import *`) or list in `pytest_plugins` (fork
/// `pluggedFixtureModules`, name-matcher.ts:4714-4732, without its per-context memo). Per `conftest.py` its star
/// imports come first, then the entries of its first `pytest_plugins` list.
pub(crate) fn plugged_fixture_modules(file_path: &str, ctx: &dyn ResolutionContext) -> Vec<String> {
    let mut modules = Vec::new();
    let mut dir = file_path.rfind('/').map_or("", |i| &file_path[..i]);
    loop {
        let conftest = if dir.is_empty() {
            "conftest.py".to_string()
        } else {
            format!("{dir}/conftest.py")
        };
        if let Some(text) = ctx.read_file(&conftest) {
            if let Some(re) = STAR_IMPORT.as_ref() {
                modules.extend(re.captures_iter(&text).map(|m| module_file(&m[1])));
            }
            let plugins = PLUGINS.as_ref().and_then(|re| re.captures(&text));
            if let (Some(list), Some(re)) = (plugins, PLUGIN.as_ref()) {
                modules.extend(re.captures_iter(&list[1]).map(|m| module_file(&m[1])));
            }
        }
        if dir.is_empty() {
            return modules;
        }
        dir = dir.rfind('/').map_or("", |i| &dir[..i]);
    }
}

/// The dotted module `a.b.c` as the file `a/b/c.py`.
fn module_file(dotted: &str) -> String {
    format!("{}.py", dotted.replace('.', "/"))
}
