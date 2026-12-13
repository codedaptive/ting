use crate::done::vcs::{site_scope, Scope};

fn zut_site_scope() {
    for (path, want) in [
        ("crates/cli-index/build.rs", Scope::Build),
        ("crates/cli-index/build/head_watch_lines.rs", Scope::Build),
        ("crates/cli-index/build/a/b.rs", Scope::Build),
        ("crates/cli-index/src/build/a.rs", Scope::Production),
        ("build/a.rs", Scope::Production),
        ("crates/build/a.rs", Scope::Production),
        ("crates/store/tests/open.rs", Scope::Test),
        ("crates/tessera-parity/tests/parity/done/vcs/judge_sites.rs", Scope::Test),
        ("crates/index/src/hooks/root_key_tests.rs", Scope::Test),
        ("crates/x/src/test_support/repo.rs", Scope::Test),
        ("crates/x/src/test-support/repo.rs", Scope::Test),
        ("crates/shared/src/test_repo.rs", Scope::Test),
        ("crates/x/src/test_support.rs", Scope::Test),
        ("crates/index/src/hooks/hooks_test_support.rs", Scope::Test),
        ("crates/vcs/src/lib.rs", Scope::Production),
        ("crates/x/src/testsuite/build_tests_helper.rs", Scope::Production),
        ("crates/x/src/build.rs.bak/a.rs", Scope::Production),
        ("crates/x/Cargo.toml", Scope::Production),
    ] {
        assert_eq!(site_scope(path), want, "{path}");
    }
}

case_table! {
    zut_site_scope,
}
