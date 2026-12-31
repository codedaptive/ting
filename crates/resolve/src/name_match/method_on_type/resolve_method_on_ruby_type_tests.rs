// codechi:test rit
//! A Ruby type's own method, else what its class's ancestry answers, read through the memo handed in.

use super::resolve_method_on_ruby_type::resolve_method_on_ruby_type;
use crate::name_match::ruby_scope::ruby_fixture::{ruby_node, ruby_project, BASE_RB};
use crate::name_match::ruby_scope::RubyMemo;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::{ResolvedBy, UnresolvedRef};
use ::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

fn found(ctx: &MemoryContext, type_name: &str, method: &str, r: &UnresolvedRef, ruby: &RubyMemo) -> Option<String> {
    resolve_method_on_ruby_type(type_name, method, r, ctx, &SwiftMemo::default(), ruby, 0.9, ResolvedBy::InstanceMethod)
        .map(|m| m.target_node_id)
}

#[test]
fn zut_a_ruby_type_takes_its_instance_method_then_what_its_ancestry_answers() {
    // fork name-matcher.ts:16490-16492: of `def self.make` and `def make`, the instance one; :16366-16371: with no
    // `Widget::helper`, a Ruby value answers from its class's real ancestry (`rubyInstanceMethodOf`, :8977-8996), where
    // `extend Finder` gives an instance nothing; a function value with two `Gadget::make` takes none,
    // ancestry included.
    let mut ctx = ruby_project();
    let g = "lib/gadget.rb";
    ctx.add_file(g, "class Gadget\n  def self.make; end\n  def make; end\nend\n");
    ctx.add_node(ruby_node("gadget", NodeKind::Class, "Gadget", g, (1, 4), false));
    ctx.add_node(ruby_node("gadget-self-make", NodeKind::Method, "Gadget::make", g, (2, 2), true));
    ctx.add_node(ruby_node("gadget-make", NodeKind::Method, "Gadget::make", g, (3, 3), false));
    let call = uref("widget-run", "x.y", EdgeKind::Calls.into(), "lib/base.rb", Language::Ruby, 21);
    let value = uref("widget-run", "x.y", ReferenceKind::FunctionRef, "lib/base.rb", Language::Ruby, 21);
    let memo = RubyMemo::default();
    for (type_name, method, r, want) in [
        ("Gadget", "make", &call, Some("gadget-make")),
        ("Widget", "helper", &call, Some("helpers-helper")),
        ("Widget", "find", &call, None),
        ("Widget", "gone", &call, None),
        ("Gadget", "make", &value, None),
    ] {
        assert_eq!(found(&ctx, type_name, method, r, &memo).as_deref(), want, "{type_name} {method}");
    }
    // The memo handed in is the one read: with `include Helpers` gone from the source, the memo that already holds
    // `Shop::Widget`'s ancestry still answers `helper`, and a fresh memo reads the new source and answers none.
    ctx.add_file("lib/base.rb", &BASE_RB.replace("    include Helpers\n", "    # no mixin\n"));
    for (label, memo, want) in [("held", &memo, Some("helpers-helper")), ("fresh", &RubyMemo::default(), None)] {
        assert_eq!(found(&ctx, "Widget", "helper", &call, memo).as_deref(), want, "{label}");
    }
}
