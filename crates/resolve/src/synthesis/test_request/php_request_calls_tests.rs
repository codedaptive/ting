// codechi:test rit
//! `php_request_calls` (4fdda779 tier-synthesizer.ts:930-939, 1145-1157).

use std::collections::HashMap;

use super::php_request_calls;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

const LARAVEL: &str = "<?php
class SongTest extends TestCase {
    public function test_it() {
        $this->actingAs($u)->getJson('api/songs');
        $this->app->get('config');
        $this->json('PUT', 'api/x', []);
        $this->getAs('api/me', $u);
        $this->postJson('api/y');
        $this->getThing('api/z');
    }
    public function getAs(string $url, $user) {
        return $this->call(\"GET\", $url);
    }
}
";

const PEST: &str = "<?php
use function Pest\\Laravel\\{get, postJson};
it('ok', fn () => get('/'));
it('posts', fn () => postJson('/x'));
$x->get('/no');
Foo::get('/no');
";

#[test]
fn zut_php_request_calls_finds_laravel_and_pest_requests_in_pass_order() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("tests/Feature/SongTest.php", LARAVEL);
    let mut helper = node(
        "getAs",
        NodeKind::Method,
        "getAs",
        "getAs",
        "tests/Feature/SongTest.php",
        Language::Php,
        11,
    );
    helper.end_line = 13;
    ctx.add_node(helper);
    for (source, expected) in [
        (
            LARAVEL,
            vec![
                ("$this->getJson", "get", "->getJson("),
                ("$this->postJson", "post", "->postJson("),
                ("$this->json", "PUT", "->json('PUT',"),
                ("$this->json", "GET", "->call(\"GET\","),
                ("$this->getAs", "get", "->getAs("),
            ],
        ),
        (
            PEST,
            vec![("get", "get", "get("), ("postJson", "post", "postJson(")],
        ),
    ] {
        let calls = php_request_calls(&ctx, source, &mut HashMap::new());
        let read: Vec<_> = calls
            .iter()
            .map(|call| {
                (
                    call.callee.as_str(),
                    call.method.as_str(),
                    &source[call.index..call.arg_at],
                )
            })
            .collect();
        assert_eq!(read, expected);
    }
}
