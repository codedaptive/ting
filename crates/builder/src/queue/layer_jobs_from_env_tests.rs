// codechi:test zut
use super::layer_jobs_from_env::layer_jobs_from_env;

#[test]
fn reads_the_repository_layer_limit() {
    for (input, expected) in [(None, 2), (Some(""), 2), (Some("0"), 2), (Some("-1"), 2), (Some("invalid"), 2), (Some("1"), 1), (Some("2"), 2), (Some("17"), 17)] {
        assert_eq!(layer_jobs_from_env(|key| {
            assert_eq!(key, "CCTING_LAYER_JOBS");
            input.map(str::to_owned)
        }), expected, "input={input:?}");
    }
}
