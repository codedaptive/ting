// codechi:test rit
//! `is_request_helper` (4fdda779 tier-synthesizer.ts:1050-1085).

use std::collections::HashMap;

use super::is_request_helper;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

const TEST: &str = "tests/Feature/SongTest.php";
const SOURCE: &str = "<?php
class SongTest extends TestCase {
    public function getAs(string $url, $user) {
        return $this->jsonAs('GET', $url, $user);
    }
    public function jsonAs(string $m, string $url, $user) {
        return $this->json($m, $url);
    }
    public function makeSong() {
        return $this->factory();
    }
    public function deepAs(string $url) {
        return $this->getAs($url, null);
    }
}
";

fn method(name: &str, file: &str, lines: (u32, u32)) -> ::shared::Node {
    let mut method = node(
        name,
        NodeKind::Method,
        name,
        name,
        file,
        Language::Php,
        lines.0,
    );
    method.end_line = lines.1;
    method
}

fn context() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file(TEST, SOURCE);
    ctx.add_file("app/Client.php", SOURCE);
    for (name, lines) in [
        ("getAs", (3, 5)),
        ("jsonAs", (6, 8)),
        ("makeSong", (9, 11)),
        ("deepAs", (12, 14)),
    ] {
        ctx.add_node(method(name, TEST, lines));
    }
    // The same body outside a test file is no helper.
    ctx.add_node(method("clientJson", "app/Client.php", (6, 8)));
    ctx
}

#[test]
fn zut_is_request_helper_follows_one_helper_level() {
    let ctx = context();
    for (names, expected) in [
        (vec!["jsonAs"], vec![true]),
        (vec!["getAs"], vec![true]),
        (vec!["makeSong"], vec![false]),
        (vec!["missing"], vec![false]),
        (vec!["clientJson"], vec![false]),
        // deepAs → getAs → jsonAs is two levels down; the depth-1 "no" for getAs is not remembered.
        (vec!["deepAs", "getAs"], vec![false, true]),
    ] {
        let mut memo = HashMap::new();
        let answers: Vec<bool> = names
            .iter()
            .map(|name| is_request_helper(&ctx, name, &mut memo, 0))
            .collect();
        assert_eq!(answers, expected, "{names:?}");
    }
}
