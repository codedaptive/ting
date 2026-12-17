// codechi:test rit
//! Exact-name matching of a bare Ruby call: the class-scope gate (fork name-matcher.ts:14557, 14589) and the caller's
//! kind among a class's instance and class method of one name (`rubyMethodsOfCallerKind`, fork `:14692`).

use super::match_by_exact_name;
use crate::driver::go::GoMemo;
use crate::name_match::ExactNameMemo;
use crate::rust::RustMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, Node, NodeKind};

const WIDGET_RB: &str = "\
class Widget
  def build; end
  def self.build; end
  def run
    build
  end
  def self.go
    build
  end
end
";

fn ruby(id: &str, kind: NodeKind, qn: &str, file: &str, lines: (u32, u32), is_static: bool) -> Node {
    let mut n = node(id, kind, qn.rsplit("::").next().unwrap_or(qn), qn, file, Language::Ruby, lines.0);
    n.end_line = lines.1;
    n.is_static = is_static.then_some(true);
    n
}

fn project() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("widget.rb", WIDGET_RB);
    for n in [
        ruby("widget", NodeKind::Class, "Widget", "widget.rb", (1, 10), false),
        ruby("inst", NodeKind::Method, "Widget::build", "widget.rb", (2, 2), false),
        ruby("stat", NodeKind::Method, "Widget::build", "widget.rb", (3, 3), true),
        ruby("run", NodeKind::Method, "Widget::run", "widget.rb", (4, 6), false),
        ruby("go", NodeKind::Method, "Widget::go", "widget.rb", (7, 9), true),
        ruby("other", NodeKind::Method, "Gadget::build", "gadget.rb", (2, 2), false),
    ] {
        ctx.add_node(n);
    }
    ctx
}

#[test]
fn ruby_bare_call_matches_its_class_and_its_callers_kind() {
    let ctx = project();
    for (caller, name, line, want) in [
        ("run", "build", 5, Some(("inst", 0.9))),
        ("go", "build", 8, Some(("stat", 0.9))),
    ] {
        let r = uref(caller, name, EdgeKind::Calls.into(), "widget.rb", Language::Ruby, line);
        let got = match_by_exact_name(&r, &ctx, &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default());
        let got = got.as_ref().map(|m| (m.target_node_id.as_str(), m.confidence));
        assert_eq!(got, want, "{caller} -> {name}");
    }
}

/// httparty's `ConnectionAdapter#connection` reads its local `http`: the only method named `http` is another class's
/// (`HTTParty::Request#http`), out of the call's class ancestry, so the bare call stays unresolved.
#[test]
fn ruby_bare_call_outside_its_class_ancestry_stays_unresolved() {
    let mut ctx = MemoryContext::default();
    let file = "lib/httparty/connection_adapter.rb";
    let source = "module HTTParty\n  class ConnectionAdapter\n    def connection\n      http = Net::HTTP.new\n      http\n    end\n  end\nend\n";
    ctx.add_file(file, source);
    for n in [
        ruby("mod", NodeKind::Module, "HTTParty", file, (1, 8), false),
        ruby("adapter", NodeKind::Class, "HTTParty::ConnectionAdapter", file, (2, 7), false),
        ruby("connection", NodeKind::Method, "HTTParty::ConnectionAdapter::connection", file, (3, 6), false),
        ruby("request-http", NodeKind::Method, "HTTParty::Request::http", "lib/httparty/request.rb", (10, 12), false),
    ] {
        ctx.add_node(n);
    }
    let r = uref("connection", "http", EdgeKind::Calls.into(), file, Language::Ruby, 5);
    let got = match_by_exact_name(&r, &ctx, &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default());
    assert_eq!(got.map(|m| m.target_node_id), None);
}
