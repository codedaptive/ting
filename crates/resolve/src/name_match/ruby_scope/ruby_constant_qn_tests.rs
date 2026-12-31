// codechi:test zit
//! Ruby constant lookup, fork `rubyConstantQn` (name-matcher.ts:9101-9107).

use super::ruby_constant_qn::ruby_constant_qn;
use super::ruby_fixture::ruby_project;

#[test]
fn ruby_constant_qn_finds_the_nearest_enclosing_namespace() {
    let ctx = ruby_project();
    for (name, scope, want) in [
        ("Base", "Shop::Widget", "Shop::Base"),
        ("Helpers", "Shop::Base", "Shop::Helpers"),
        ("Finder", "Shop::Widget", "Finder"),
        ("Nope", "Shop", "Nope"),
        ("Widget", "", "Widget"),
        ("Shop", "Shop::Widget", "Shop"),
    ] {
        assert_eq!(ruby_constant_qn(name, scope, &ctx), want, "{name} in {scope}");
    }
}
