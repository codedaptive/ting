//! Ruby member calls through the fork's `matchMethodCall` (name-matcher.ts:24374-25546): the typed step and
//! strategies 1-3 with Ruby's rules, over source files and hand-made extractor-shaped nodes from jnunemaker/httparty.

use ::resolve_driver::ReferenceResolver;
use resolve_context_memory::MemoryContext;
use resolve_base_model::context::ResolutionContext;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::{EdgeKind, Language, Node, NodeKind, ReferenceKind};

fn node(kind: NodeKind, qualified: &str, file: &str, start: u32, end: u32, is_static: bool) -> Node {
    Node {
        id: format!("{}:{file}:{qualified}:{start}", kind.as_str()),
        kind, name: qualified.rsplit("::").next().unwrap().into(),
        qualified_name: qualified.into(), file_path: file.into(), language: Language::Ruby,
        start_line: start, end_line: end, start_column: 0, end_column: 0,
        docstring: None, signature: None, visibility: None, is_exported: None,
        is_async: None, is_static: is_static.then_some(true), is_abstract: None, decorators: None,
        type_parameters: None, return_type: None, updated_at: 0,
    }
}

const OTHER_REQUEST: &str = "lib/other/request.rb";
const REQUEST: &str = "lib/httparty/request.rb";
const CURL: &str = "lib/httparty/logger/curl_formatter.rb";
const HASH_CONVERSIONS: &str = "lib/httparty/hash_conversions.rb";
const HEADERS: &str = "lib/httparty/headers.rb";
const ADAPTER: &str = "lib/httparty/connection_adapter.rb";
const SSL_SERVER: &str = "spec/support/ssl_test_server.rb";
const SSL_SPEC: &str = "spec/httparty/ssl_spec.rb";

const FILES: &[(&str, &str)] = &[
    (OTHER_REQUEST, "module Other\n  class Request\n    def raw_body; end\n  end\nend\n"),
    (REQUEST, r#"module HTTParty
  class Request
    def raw_body
      @raw_body
    end

    def http
      @http
    end
  end
end
"#),
    (CURL, r#"module HTTParty
  module Logger
    class CurlFormatter
      def log_request
        request.raw_body
        options.key?(:x)
      end
    end
  end
end
"#),
    (HASH_CONVERSIONS, r#"module HTTParty
  module HashConversions
    def self.to_params(hash)
      hash
    end
  end
end
"#),
    (HEADERS, "module HTTParty\n  class Headers\n    def key?(k); end\n  end\nend\n"),
    (ADAPTER, r#"module HTTParty
  class ConnectionAdapter
    def connection
      http = Net::HTTP.new(1)
      http
      HashConversions.to_params({})
    end
  end
end
"#),
    (SSL_SERVER, "class SSLTestServer\n  def start; end\nend\n"),
    (SSL_SPEC, r#"class SSLSpec
  def run
    test_server = SSLTestServer.new(1)
    test_server.start
  end
end
"#),
];

fn project() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for (file, text) in FILES {
        ctx.add_file(file, text);
    }
    for n in [
        node(NodeKind::Module, "Other", OTHER_REQUEST, 1, 5, false),
        node(NodeKind::Class, "Other::Request", OTHER_REQUEST, 2, 4, false),
        node(NodeKind::Method, "Other::Request::raw_body", OTHER_REQUEST, 3, 3, false),
        node(NodeKind::Module, "HTTParty", REQUEST, 1, 11, false),
        node(NodeKind::Class, "HTTParty::Request", REQUEST, 2, 10, false),
        node(NodeKind::Method, "HTTParty::Request::raw_body", REQUEST, 3, 5, false),
        node(NodeKind::Method, "HTTParty::Request::http", REQUEST, 7, 9, false),
        node(NodeKind::Module, "HTTParty", CURL, 1, 9, false),
        node(NodeKind::Module, "HTTParty::Logger", CURL, 2, 8, false),
        node(NodeKind::Class, "HTTParty::Logger::CurlFormatter", CURL, 3, 7, false),
        node(NodeKind::Method, "HTTParty::Logger::CurlFormatter::log_request", CURL, 4, 6, false),
        node(NodeKind::Module, "HTTParty", HASH_CONVERSIONS, 1, 7, false),
        node(NodeKind::Module, "HTTParty::HashConversions", HASH_CONVERSIONS, 2, 6, false),
        node(NodeKind::Method, "HTTParty::HashConversions::to_params", HASH_CONVERSIONS, 3, 5, true),
        node(NodeKind::Module, "HTTParty", HEADERS, 1, 5, false),
        node(NodeKind::Class, "HTTParty::Headers", HEADERS, 2, 4, false),
        node(NodeKind::Method, "HTTParty::Headers::key?", HEADERS, 3, 3, false),
        node(NodeKind::Module, "HTTParty", ADAPTER, 1, 9, false),
        node(NodeKind::Class, "HTTParty::ConnectionAdapter", ADAPTER, 2, 8, false),
        node(NodeKind::Method, "HTTParty::ConnectionAdapter::connection", ADAPTER, 3, 7, false),
        node(NodeKind::Class, "SSLTestServer", SSL_SERVER, 1, 3, false),
        node(NodeKind::Method, "SSLTestServer::start", SSL_SERVER, 2, 2, false),
        node(NodeKind::Class, "SSLSpec", SSL_SPEC, 1, 6, false),
        node(NodeKind::Method, "SSLSpec::run", SSL_SPEC, 2, 5, false),
    ] {
        ctx.add_node(n);
    }
    ctx
}

/// The `calls` edges at `line` of the reference `name` written in `from` inside the node `from_qn`.
fn calls(name: &str, from: &str, from_qn: &str, line: u32) -> Vec<(String, Option<f64>, Option<String>)> {
    let ctx = project();
    let caller = ctx.get_nodes_in_file(from).into_iter().find(|n| n.qualified_name == from_qn).unwrap();
    let reference = UnresolvedRef {
        from_node_id: caller.id.clone(), reference_name: name.into(),
        reference_kind: ReferenceKind::Edge(EdgeKind::Calls), line, column: 0,
        file_path: from.into(), language: Language::Ruby,
        candidates: None, row_id: None, name_tail: None,
    };
    let resolver = ReferenceResolver::new(&ctx);
    let resolved = resolver.resolve_one(&reference).into_iter().collect::<Vec<_>>();
    resolver.create_edges(&resolved).into_iter()
        .filter(|edge| edge.kind == EdgeKind::Calls && edge.line == Some(line))
        .map(|edge| {
            let meta = edge.metadata.as_ref();
            (
                ctx.get_node_by_id(&edge.target).unwrap().qualified_name,
                meta.and_then(|m| m.get("confidence")).and_then(|v| v.as_f64()),
                meta.and_then(|m| m.get("resolvedBy")).and_then(|v| v.as_str()).map(String::from),
            )
        })
        .collect()
}

fn edge(target: &str, confidence: f64, by: &str) -> Vec<(String, Option<f64>, Option<String>)> {
    vec![(target.to_string(), Some(confidence), Some(by.to_string()))]
}

pub(crate) const CASES: &[crate::Case] = &[
    ("ruby_receiver_named_after_the_class_constant_lookup_finds", || {
        // Fork strategy 2 (name-matcher.ts:25242-25294) with Ruby's order (:25254-25258): inside
        // `HTTParty::Logger::CurlFormatter`, `Request` is `HTTParty::Request`, not `Other::Request` indexed first, 0.8.
        assert_eq!(
            calls("request.raw_body", CURL, "HTTParty::Logger::CurlFormatter::log_request", 5),
            edge("HTTParty::Request::raw_body", 0.8, "instance-method"),
        );
    }),
    ("ruby_lone_method_of_a_module_named_by_its_receiver", || {
        // Fork strategy 3 (:25409-25444) with the untyped-receiver gate (:25432-25435): `HashConversions` names the
        // owner of the one `to_params`, 0.7.
        assert_eq!(
            calls("HashConversions.to_params", ADAPTER, "HTTParty::ConnectionAdapter::connection", 6),
            edge("HTTParty::HashConversions::to_params", 0.7, "instance-method"),
        );
    }),
    ("ruby_core_predicate_on_a_receiver_naming_no_owner_is_no_edge", || {
        // Fork :25429-25431 with RUBY_STD_METHODS (:6840-6853): `options.key?` is a Hash's, not the one project `key?`.
        assert_eq!(calls("options.key?", CURL, "HTTParty::Logger::CurlFormatter::log_request", 6), vec![]);
    }),
    ("ruby_local_typed_by_its_new_call", || {
        // Fork typed step (:24591, :24834): `test_server = SSLTestServer.new(...)` types the receiver, 0.9.
        assert_eq!(
            calls("test_server.start", SSL_SPEC, "SSLSpec::run", 4),
            edge("SSLTestServer::start", 0.9, "instance-method"),
        );
    }),
    ("ruby_bare_call_reaches_no_other_class_method", || {
        // Fork :14557, :14589: a bare `http` in `ConnectionAdapter#connection` is no method of another class's ancestry.
        assert_eq!(calls("http", ADAPTER, "HTTParty::ConnectionAdapter::connection", 5), vec![]);
    }),
];
