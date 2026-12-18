// codechi:test zut
use super::JobStart;

#[test]
fn only_a_finished_automatic_job_releases_the_build_claim() {
    for (explicit, start, release) in [
        (false, None, true),
        (false, Some(JobStart::Seeded), true),
        (false, Some(JobStart::AlreadyInitialized), true),
        (false, Some(JobStart::Handed("layer".into())), false),
        (true, None, false),
        (true, Some(JobStart::Handed("layer".into())), false),
    ] {
        assert_eq!(JobStart::releases_claim(explicit, start.as_ref()), release, "{explicit} {start:?}");
    }
}
