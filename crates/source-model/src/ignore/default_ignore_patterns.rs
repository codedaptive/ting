//! The built-in ignore patterns every scan applies, the fork's `DEFAULT_IGNORE_PATTERNS` (`src/extraction/index.ts`).

use super::jvm_build_package_dirs::JVM_BUILD_PACKAGE_DIRS;

/// Dependency, build, cache and tooling output directories across the supported ecosystems, curated from the
/// github/gitignore templates, so the graph reflects the project's code without needing a `.gitignore`. They apply
/// to tracked files too; a `.gitignore` negation (`!vendor/`) is the only opt-in. First-party-prone names (`packages`,
/// `lib`, `app`, `bin`, `src`, `deps`, `env`, `tmp`) are deliberately absent.
const DEFAULT_IGNORE_DIRS: [&str; 62] = [
    // JS / TS dependencies, framework and bundler output.
    "node_modules", "bower_components", "jspm_packages", "web_modules", ".yarn", ".pnpm-store",
    ".next", ".nuxt", ".svelte-kit", ".turbo", ".vite", ".parcel-cache", ".angular",
    ".docusaurus", "storybook-static", ".vinxi", ".nitro", "out-tsc", ".vercel", ".netlify", ".wrangler",
    // Build output, test coverage.
    "dist", "build", "out", ".output", "coverage", ".nyc_output",
    // Python.
    "__pycache__", "__pypackages__", ".venv", "venv", ".pixi", ".pdm-build",
    ".mypy_cache", ".pytest_cache", ".ruff_cache", ".tox", ".nox", ".hypothesis", ".ipynb_checkpoints", ".eggs",
    // Rust / JVM, .NET, vendored deps (Go, Composer, Bundler).
    "target", ".gradle", "obj", "vendor",
    // Swift / iOS, Dart / Flutter, native.
    ".build", "Pods", "Carthage", "DerivedData", ".swiftpm", ".dart_tool", ".pub-cache",
    ".cxx", ".externalNativeBuild", "vcpkg_installed",
    // Scala tooling, Lua rocks, Delphi IDE backups (duplicate .pas source), generic cache.
    ".bloop", ".metals", "lua_modules", ".luarocks", "__history", "__recovery", ".cache",
];

/// Android resource directory types: a `res/` tree of layouts, drawables and value bags yields no code symbol, yet
/// dominates an Android app. `res/raw/` is left indexed (it can hold a `.sql` or a `.js`).
const ANDROID_RES_TYPES: [&str; 12] =
    ["anim", "animator", "color", "drawable", "font", "layout", "menu", "mipmap", "navigation", "transition", "values", "xml"];

/// The patterns, in the fork's order: the directories, Python egg metadata, CMake and Bazel trees, the Android
/// resource folders at any depth with their qualifier variants, then two re-includes. A JVM package named `build`
/// is re-included (the folder only; other defaults still apply below it), and so is any `build` folder below `src/`,
/// whose hand-written source `DefaultIgnore::ignores` keeps while dropping what a build writes there.
pub(crate) fn default_ignore_patterns() -> Vec<String> {
    let mut patterns: Vec<String> = DEFAULT_IGNORE_DIRS.iter().map(|dir| format!("{dir}/")).collect();
    patterns.extend(["*.egg-info/", "cmake-build-*/", "bazel-*/"].map(String::from));
    patterns.extend(ANDROID_RES_TYPES.iter().map(|kind| format!("**/res/{kind}*/")));
    patterns.extend(JVM_BUILD_PACKAGE_DIRS.iter().map(|dir| format!("!{dir}")));
    patterns.push("!**/src/**/build/".to_string());
    patterns
}
