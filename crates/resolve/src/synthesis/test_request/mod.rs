//! Test request synthesis: a Spring or Laravel test's request onto the route it reaches (fork 4fdda779,
//! tier-synthesizer.ts:905-1218, with the HTTP route matching of :377-461 and the source reading of :69-153).

mod arguments_at;
mod captures_not_after;
mod close_paren;
mod collect_test_requests;
mod has_test_request_pattern;
mod hole;
mod http_route;
mod http_routes;
mod is_request_helper;
mod is_test_request_file;
mod jvm_request_calls;
mod match_http;
mod php_request_calls;
mod read_request_path;
mod request_call;
mod request_path;
mod template_end;
mod test_request_edges;
mod test_request_path;
mod test_site;
mod test_verbs;
mod this_rooted_calls;

use arguments_at::arguments_at;
use captures_not_after::captures_not_after;
use close_paren::close_paren;
use collect_test_requests::collect_test_requests;
pub use has_test_request_pattern::has_test_request_pattern;
use hole::HOLE;
use http_route::HttpRoute;
use http_routes::http_routes;
use is_request_helper::is_request_helper;
use is_test_request_file::is_test_request_file;
use jvm_request_calls::jvm_request_calls;
use match_http::match_http;
use php_request_calls::php_request_calls;
use read_request_path::read_request_path;
use request_call::RequestCall;
use request_path::RequestPath;
use crate::frameworks::object_literal::skip_js_space;
use template_end::template_end;
pub use test_request_edges::test_request_edges;
use test_request_path::test_request_path;
use test_site::TestSite;
use test_verbs::TEST_VERBS;
use this_rooted_calls::this_rooted_calls;

#[cfg(test)]
mod arguments_at_tests;
#[cfg(test)]
mod captures_not_after_tests;
#[cfg(test)]
mod close_paren_tests;
#[cfg(test)]
mod collect_test_requests_tests;
#[cfg(test)]
mod has_test_request_pattern_tests;
#[cfg(test)]
mod http_routes_tests;
#[cfg(test)]
mod is_request_helper_tests;
#[cfg(test)]
mod is_test_request_file_tests;
#[cfg(test)]
mod jvm_request_calls_tests;
#[cfg(test)]
mod match_http_tests;
#[cfg(test)]
mod php_request_calls_tests;
#[cfg(test)]
mod read_request_path_tests;
#[cfg(test)]
mod route_graph_fixture;
#[cfg(test)]
mod template_end_tests;
#[cfg(test)]
mod test_request_edges_tests;
#[cfg(test)]
mod test_request_path_tests;
#[cfg(test)]
mod this_rooted_calls_tests;

mod test_request_reach;
pub(crate) use test_request_reach::test_request_reach;
#[cfg(test)]
mod test_request_reach_tests;
