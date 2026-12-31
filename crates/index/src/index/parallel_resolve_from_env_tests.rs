// codechi:test zut
use super::parallel_resolve_from_env::parallel_resolve_from_env;

#[test]
fn zut_from_env_only_exact_one_disables_parallel_resolution() {
    for (value, expected) in [
        (None, true),
        (Some("1"), false),
        (Some(""), true),
        (Some("0"), true),
        (Some("true"), true),
        (Some(" 1"), true),
        (Some("yes"), true),
    ] {
        let env = |name: &str| {
            if name == "CCTING_NO_PARALLEL_RESOLVE" {
                value.map(str::to_owned)
            } else {
                None
            }
        };
        assert_eq!(parallel_resolve_from_env(&env), expected, "value: {value:?}");
    }
}
