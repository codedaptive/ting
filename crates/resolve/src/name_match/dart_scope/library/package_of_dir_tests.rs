// codechi:test zit
//! Fork `dart-libraries.ts:416-439`: `packageOfDir`.

use super::library_test_support::with_files;
use super::package_of_dir::package_of_dir;
use super::pub_package::PubPackage;

#[test]
fn dart_nearest_pubspec_names_the_package() {
    let files = [("pubspec.yaml", "name: outer\n"), ("pkgs/inner/pubspec.yaml", "description: x\nname: 'inner'\n")];
    let package = with_files(&files, |cx| package_of_dir("pkgs/inner/lib/src", cx));
    assert_eq!(package, Some(PubPackage { name: "inner".into(), root: "pkgs/inner".into() }));
}

#[test]
fn dart_a_pubspec_without_a_name_is_passed_by() {
    let files = [("pubspec.yaml", "name: outer\n"), ("tool/pubspec.yaml", "version: 1\n")];
    let package = with_files(&files, |cx| package_of_dir("tool", cx));
    assert_eq!(package, Some(PubPackage { name: "outer".into(), root: String::new() }));
}

#[test]
fn dart_no_pubspec_is_no_package() {
    assert_eq!(with_files(&[], |cx| package_of_dir("lib", cx)), None);
}
