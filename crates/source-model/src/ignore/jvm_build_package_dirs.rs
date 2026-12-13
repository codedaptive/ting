//! `JVM_BUILD_PACKAGE_DIRS`: the folders named `build` that are JVM packages, not build output.

/// `build` is also a legal JVM package segment: under a conventional source root (any source set: `main`, `test`,
/// `androidTest`, ...) a folder of that name is a package, so its subtree stays indexed.
pub(crate) const JVM_BUILD_PACKAGE_DIRS: [&str; 3] = [
    "**/src/*/java/**/build/",
    "**/src/*/kotlin/**/build/",
    "**/src/*/scala/**/build/",
];
