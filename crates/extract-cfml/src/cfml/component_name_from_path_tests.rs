// codechi:test zit
//! Component names from file paths.

use super::CfmlExtractor;
use ::shared::Language;

#[test]
fn zut_component_name_is_the_file_name_without_a_cfml_extension() {
    for (path, expected) in [
        ("svc/UserService.cfc", "UserService"),
        ("a\\b\\Page.CFM", "Page"),
        ("Handler.cfs", "Handler"),
        ("lib/helper.js", "helper.js"),
        ("cfc", "cfc"),
        (".cfc", ""),
        ("dir/", "dir/"),
    ] {
        let extractor = CfmlExtractor::new(path, "", Language::Cfml, 0);
        assert_eq!(extractor.component_name_from_path(), expected, "{path}");
    }
}
