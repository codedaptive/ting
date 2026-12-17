// codechi:test rit
//! Fork `rubyInstanceMethodOf` (name-matcher.ts:8977-8996).

use super::ruby_fixture::ruby_project;
use super::ruby_instance_method_of::ruby_instance_method_of;
use super::ruby_memo::RubyMemo;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

#[test]
fn zut_ruby_instance_method_of_walks_the_instance_ancestry_of_the_class_found() {
    let ctx = ruby_project();
    let memo = RubyMemo::default();
    // Inside `Shop::Widget` (lib/base.rb:21) `Widget` is `Shop::Widget`; at the top of another file `Base` is read
    // without its namespace and is any class of that name. An instance answers what the class includes and prepends,
    // not what it extends; of an ancestor's methods the instance one comes first, else its first.
    for (file, line, type_name, name, want) in [
        ("lib/base.rb", 21, "Widget", "build", Some("widget-build")),
        ("lib/base.rb", 21, "Widget", "helper", Some("helpers-helper")),
        ("lib/base.rb", 21, "Widget", "track", Some("tracked-track")),
        ("lib/base.rb", 21, "Widget", "find", None),
        ("lib/top.rb", 1, "Base", "shout", Some("loud-shout")),
        ("lib/top.rb", 1, "Nothing", "shout", None),
    ] {
        let r = uref("c", &format!("x.{name}"), EdgeKind::Calls.into(), file, Language::Ruby, line);
        let got = ruby_instance_method_of(type_name, name, &r, &ctx, &memo).map(|n| n.id);
        assert_eq!(got.as_deref(), want, "{type_name} {name}");
    }
}
