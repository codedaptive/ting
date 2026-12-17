// codechi:test zit
use super::{add_route_to, destinations_for_href, test_support::route, RouteTable};
use crate::frameworks::href::parse_href_expression;

// Fork frameworks/nextjs.ts:188-201.
#[test]
fn zut_conditional_destinations_keep_arm_order_and_display() {
    let mut table = RouteTable::default();
    add_route_to(&mut table, "/a", route("a"));
    add_route_to(&mut table, "/b", route("b"));
    let href = parse_href_expression("cond ? '/a' : '/b'").unwrap();
    let out = destinations_for_href(&href, &table);
    assert_eq!(out.iter().map(|d| d.node.id.as_str()).collect::<Vec<_>>(), ["a", "b"]);
    assert_eq!(out.iter().map(|d| d.href.display.as_str()).collect::<Vec<_>>(), ["/a", "/b"]);
}

// Fork frameworks/nextjs.ts:189-199.
#[test]
fn zut_duplicate_destination_is_only_returned_once() {
    let mut table = RouteTable::default();
    add_route_to(&mut table, "/a", route("a"));
    let href = parse_href_expression("cond ? '/a?x=1' : '/a?x=2'").unwrap();
    let out = destinations_for_href(&href, &table);
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].href.display, "/a?x=1");
}

// Fork frameworks/nextjs.ts:153-164.
#[test]
fn zut_absolute_url_retains_its_path() {
    let mut table = RouteTable::default();
    add_route_to(&mut table, "/a", route("a"));
    let href = parse_href_expression("'https://example.test/a'").unwrap();
    assert_eq!(destinations_for_href(&href, &table)[0].node.id, "a");
}

// Fork frameworks/nextjs.ts:153-158.
#[test]
fn zut_relative_href_has_no_destinations() {
    let mut table = RouteTable::default();
    add_route_to(&mut table, "/a", route("a"));
    let href = parse_href_expression("'a'").unwrap();
    assert!(destinations_for_href(&href, &table).is_empty());
}

// Fork frameworks/nextjs.ts:159-170.
#[test]
fn zut_percent_encoded_segment_is_decoded() {
    let mut table = RouteTable::default();
    add_route_to(&mut table, "/café", route("cafe"));
    let href = parse_href_expression("'/caf%C3%A9'").unwrap();
    assert_eq!(destinations_for_href(&href, &table)[0].node.id, "cafe");
}

// Fork frameworks/nextjs.ts:166-172: `decodeURIComponent` throws on a malformed escape; the segment stays as written.
#[test]
fn zut_malformed_percent_segment_is_kept_as_written() {
    let mut table = RouteTable::default();
    add_route_to(&mut table, "/100%", route("percent"));
    add_route_to(&mut table, "/%+1", route("plus"));
    let href = parse_href_expression("cond ? '/100%' : '/%+1'").unwrap();
    let out = destinations_for_href(&href, &table);
    assert_eq!(out.iter().map(|d| d.node.id.as_str()).collect::<Vec<_>>(), ["percent", "plus"]);
}

// Fork frameworks/nextjs.ts:163: a segment holding an interpolation is a hole, which fills a parameter.
#[test]
fn zut_template_hole_fills_a_parameter() {
    let mut table = RouteTable::default();
    add_route_to(&mut table, "/article/:slug", route("article"));
    let href = parse_href_expression("`/article/${slug}`").unwrap();
    let out = destinations_for_href(&href, &table);
    assert_eq!(out[0].node.id, "article");
    assert_eq!(out[0].href.display, "/article/${…}");
}
