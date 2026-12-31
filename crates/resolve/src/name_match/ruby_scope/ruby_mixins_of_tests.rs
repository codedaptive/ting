// codechi:test rit
//! Fork `rubyMixinsOf` (name-matcher.ts:8914-8943).

use super::ruby_fixture::{ruby_node, ruby_project};
use super::ruby_memo::RubyMemo;
use super::ruby_mixins::RubyMixins;
use super::ruby_mixins_of::ruby_mixins_of;
use ::resolve_base::context::{MemoryContext, ResolutionContext};
use ::shared::NodeKind;

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

#[test]
fn ruby_mixins_of_reads_the_declaration_body() {
    let ctx = ruby_project();
    let memo = RubyMemo::default();
    let decl = |id: &str| ctx.get_node_by_id(id).unwrap();
    let rows = [
        (
            "widget",
            RubyMixins {
                prepended: names(&["Shop::Tracked"]),
                included: names(&["Shop::Loud", "Kernelish"]),
                extended: names(&["Finder"]),
                superclass: Some("Shop::Base".into()),
            },
        ),
        ("base", RubyMixins { included: names(&["Shop::Loud", "Shop::Helpers"]), ..RubyMixins::default() }),
        ("shop", RubyMixins::default()),
    ];
    for (id, want) in rows {
        assert_eq!(*ruby_mixins_of(&decl(id), &ctx, &memo), want, "{id}");
    }
}

#[test]
fn ruby_mixins_of_ends_a_list_where_a_call_starts() {
    for (line, want) in [
        ("  include A, B.new", RubyMixins { included: names(&["A"]), ..RubyMixins::default() }),
        ("  include RouteSet.new.tap { }.url_helpers", RubyMixins::default()),
        ("  include C(1)", RubyMixins::default()),
        ("  extend ::Top", RubyMixins { extended: names(&["Top"]), ..RubyMixins::default() }),
        ("  prepend P , Q", RubyMixins { prepended: names(&["P", "Q"]), ..RubyMixins::default() }),
    ] {
        let mut ctx = MemoryContext::default();
        ctx.add_file("m.rb", &format!("class M < ::Root\n{line}\nend\n"));
        let mut want = want;
        want.superclass = Some("Root".into());
        let decl = ruby_node("m", NodeKind::Class, "M", "m.rb", (1, 3), false);
        assert_eq!(*ruby_mixins_of(&decl, &ctx, &RubyMemo::default()), want, "{line}");
    }
}
