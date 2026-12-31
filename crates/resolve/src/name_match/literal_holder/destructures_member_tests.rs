// codechi:test rit
//! `destructures_member`: a member bound under its own name by a pattern destructured off the whole path.

use super::destructures_member::destructures_member;
use ::resolve_base::test_support::context_of;

#[test]
fn zut_destructures_member_off_a_path() {
    for (source, path, member, expected) in [
        ("const { load } = App;", "App", "load", true),
        ("const { a, load = f } = App;", "App", "load", true),
        ("const { load } = window.App;", "App", "load", true),
        ("const { load } = App . utils;", "App.utils", "load", true),
        ("const { load } = App.utils;", "App", "load", false),
        ("const { x: load } = App;", "App", "load", false),
        ("const { load: x } = App;", "App", "load", false),
        ("const { load, x: load } = App;", "App", "load", false),
        ("const { load } = App.make();", "App", "load", false),
        ("const { load } = App[0];", "App", "load", false),
        ("const { load } /* note */ = App;", "App", "load", true),
        ("// const { load } = App;", "App", "load", false),
        ("const s = '{ load } = App';", "App", "load", false),
        ("if ({ load } == App) {}", "App", "load", false),
    ] {
        let mut ctx = context_of(Vec::new());
        ctx.add_file("use.js", source);
        assert_eq!(destructures_member("use.js", path, member, &ctx), expected, "{source} {path}");
    }
    assert!(!destructures_member("none.js", "App", "load", &context_of(Vec::new())));
}
