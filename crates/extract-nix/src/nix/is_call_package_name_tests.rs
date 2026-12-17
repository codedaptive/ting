// codechi:test zut
use super::is_call_package_name;

#[test]
fn bare_and_selected_call_package_names_match() {
    for name in ["callPackage", "callPackages", "pkgs.callPackage", "self.callPackages"] {
        assert!(is_call_package_name(name), "{name}");
    }
}

#[test]
fn look_alike_names_do_not() {
    for name in ["callPackageWith", "mycallPackage", "pkgs.callPackage.override", "import"] {
        assert!(!is_call_package_name(name), "{name}");
    }
}
