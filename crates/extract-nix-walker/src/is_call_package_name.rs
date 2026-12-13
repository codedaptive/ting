//! nix.ts:127-138 `isCallPackageName`: nixpkgs' `callPackage ./pkg.nix { }` loads a file as `import` does.

/// Whether `name` is `callPackage` or `callPackages`, bare or as the last segment of a select (`pkgs.callPackage`).
pub(crate) fn is_call_package_name(name: &str) -> bool {
    name == "callPackage" || name == "callPackages" || name.ends_with(".callPackage") || name.ends_with(".callPackages")
}
