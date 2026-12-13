//! `kmp_source_set`: the Kotlin Multiplatform source set a file is in (fork `kmpSourceSet`, `import-resolver.ts:2750-2753`).

/// The source set a file is in: `androidMain` of `lib/src/androidMain/kotlin/a/Util.kt`; `None` outside any `src/<set>/`.
/// The first `src` directory that has a directory below it decides.
pub(crate) fn kmp_source_set(file_path: &str) -> Option<&str> {
    let parts: Vec<&str> = file_path.split('/').collect();
    parts
        .windows(3)
        .find(|w| w[0] == "src" && !w[1].is_empty())
        .map(|w| w[1])
}
