//! `build_output_folder_under_src`: a file a build step could have written into a `build` folder below `src/`.

use std::sync::LazyLock;

use super::jvm_build_package_dirs::JVM_BUILD_PACKAGE_DIRS;
use shared_files::GitignoreRules;

/// Source no compiler or bundler writes into a build folder: TypeScript (and its module and ArkTS variants), JSX,
/// Vue, Svelte and Astro components, whose builds emit JavaScript, declarations, CSS and maps; and Go, C# and Rust,
/// whose toolchains write elsewhere. Python, C, C++, PHP and Java are left out: setuptools, CMake and WordPress
/// builds write those into `build/`.
const HAND_WRITTEN_SOURCE: [&str; 12] = [
    ".ts", ".mts", ".cts", ".tsx", ".ets", ".jsx", ".vue", ".svelte", ".astro", ".go", ".cs", ".rs",
];

/// TypeScript declarations, which `tsc` writes beside its JavaScript.
const DECLARATION_FILE: [&str; 4] = [".d.ts", ".d.mts", ".d.cts", ".d.ets"];

/// The JVM packages named `build`, whose whole subtree stays indexed.
static JVM_BUILD_PACKAGES: LazyLock<GitignoreRules> =
    LazyLock::new(|| GitignoreRules::from_lines(&JVM_BUILD_PACKAGE_DIRS));

/// The fork's `buildOutputFolderUnderSrc`: when `rel` is a file in a `build` folder below a `src` folder (any case)
/// and is not hand-written source, that `build` folder with a trailing slash (`src/build/` for
/// `src/build/bundle.js`); otherwise `None`. The first such folder counts; a JVM package named `build` does not. A
/// path with no `.` in its name is left alone: it is a directory, never a file a build writes.
pub(crate) fn build_output_folder_under_src(rel: &str) -> Option<String> {
    let name = rel[rel.rfind('/').map_or(0, |slash| slash + 1)..].to_lowercase();
    let hand_written = HAND_WRITTEN_SOURCE.iter().any(|ext| name.ends_with(ext))
        && !DECLARATION_FILE.iter().any(|ext| name.ends_with(ext));
    if !name.contains('.') || hand_written {
        return None;
    }
    let parts: Vec<&str> = rel.split('/').collect();
    let mut in_src = false;
    for (i, part) in parts[..parts.len() - 1].iter().enumerate() {
        let part = part.to_lowercase();
        if part == "src" {
            in_src = true;
        } else if part == "build" && in_src {
            let folder = format!("{}/", parts[..=i].join("/"));
            return (!JVM_BUILD_PACKAGES.ignores(&folder)).then_some(folder);
        }
    }
    None
}
