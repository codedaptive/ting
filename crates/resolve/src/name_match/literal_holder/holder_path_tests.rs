// codechi:test rit
//! `holder_path`: a declared holder's name, or the dotted path it was hung on with a global-object root dropped.

use super::holder_path::holder_path;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn zut_holder_path_of_declared_and_hung_holders() {
    for (qualified_name, name, expected) in [
        ("App", "App", "App"),
        ("outer::App", "App", "App"),
        ("App.utils", "utils", "App.utils"),
        ("window.App", "App", "App"),
        ("globalThis.App.utils", "utils", "App.utils"),
        ("init::window.App", "App", "App"),
        ("self.App", "App", "self.App"),
        ("window.globalThis.App", "App", "globalThis.App"),
    ] {
        let n = node("n", NodeKind::Constant, name, qualified_name, "a.js", Language::Javascript, 1);
        assert_eq!(holder_path(&n), expected, "{qualified_name}");
    }
}
