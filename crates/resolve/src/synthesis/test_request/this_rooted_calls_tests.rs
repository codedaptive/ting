// codechi:test zut
//! `this_rooted_calls` (4fdda779 tier-synthesizer.ts:1087-1117).

use super::this_rooted_calls;

#[test]
fn zut_this_rooted_calls_accepts_only_call_chains_from_this() {
    for (source, expected) in [
        ("$this->get('/x')", true),
        ("$this->actingAs($u)->get('/x')", true),
        (
            "$this->withHeaders(['a' => 'b'])\n    ->actingAs($u) ->get('/x')",
            true,
        ),
        ("$this->a()->b()->c()->d()->e()->get('/x')", true),
        ("$this->app->get('config')", false),
        ("$client->get('/x')", false),
        ("$this->a(\n$x->get('/x')", false),
        ("$other->get('/x')", false),
    ] {
        let arrow = source.rfind("->get").unwrap();
        assert_eq!(this_rooted_calls(source, arrow), expected, "{source}");
    }
}
